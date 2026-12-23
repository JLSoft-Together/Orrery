import AppKit
import OrreryBridge
import OrreryUI
import Router
import FeatureNotify

extension AppController {
    func installNotifier(app: AppModel, env: [String: String]) {
        guard env["ORRERY_SOURCE"] != "fixture", env["ORRERY_SNAPSHOT_DIR"] == nil, Bundle.main.bundleIdentifier != nil else { return }
        let poster = UserNotificationPoster { [weak self] ref, changes in
            guard let self, let app = self.app else { return }
            self.window?.makeKeyAndOrderFront(nil)
            NSApp.activate()
            if changes { app.viewDiff(ref) } else { app.openSession(ref) }
        }
        poster.onReply = { [weak self, weak poster] ref, text in
            guard let self, let input = self.replyInput else { return Task { "offline" } }
            let target = self.app?.noticeTarget(for: ref)
            let notice = FfiNoticeReply(slot: self.core.slot)
            return Task {
                if let target, let paneKey = target.paneKey {
                    let refused = await notice.refusal(paneKey: paneKey, itemId: target.id, stamp: target.stamp, text: text)
                    if refused != nil { await poster?.post(notice: NoticeMapping.replyRefused()) }
                    return refused
                }
                return await input.reply(text, session: ref) == .sent ? nil : "unavailable"
            }
        }
        poster.onNoticeAction = { [weak self] link in
            switch NoticeLinkRoute.decide(link) {
            case .web(let u): NSWorkspace.shared.open(u)
            case .core: self?.links.receive(link)
            case .alert(let target):
                self?.reopen()
                NSApp.activate()
                self?.app?.openAlert(target)
            case .reveal:
                self?.reopen()
                NSApp.activate()
            }
        }
        poster.onNoticeReply = { [weak self, weak poster] request in
            guard let self else { return Task { "offline" } }
            let notice = FfiNoticeReply(slot: self.core.slot)
            return Task {
                let refused = await notice.refusal(paneKey: request.paneKey, itemId: request.itemId, stamp: request.stamp, text: request.text)
                if refused != nil { await poster?.post(notice: NoticeMapping.replyRefused()) }
                return refused
            }
        }
        poster.onAuthorization = { [weak self] allowed in
            self?.app?.settings.notificationsBlocked = !allowed
            if !allowed { _ = NSApp.requestUserAttention(.informationalRequest) }
        }
        self.poster = poster
        app.alerts.post = { [poster] notice in Task { await poster.post(notice: notice) } }
        let settings = app.settings
        app.notifier = Notifier(
            poster: poster, enabled: { settings.notifications }, appActive: { NSApp.isActive },
            groupEnabled: { settings.prefs.flag("notifyGroup") },
            levelAllows: { settings.prefs.allowsInApp($0.kind.levelKind) && settings.notifyLevels.allows($0.project, kind: $0.kind.levelKind) }
        )
        app.notifier?.chime = { if settings.prefs.chimes() { NSSound(named: "Glass")?.play() } }
    }
}
