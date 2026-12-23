import AppKit
import Foundation
import OrreryBridge
import OrreryUI

public struct SetupDoors {
    public var open: @MainActor (URL) -> Void = { NSWorkspace.shared.open($0) }
    public var pickFolder: @MainActor (_ prompt: String, _ done: @escaping @MainActor (String?) -> Void) -> Void = { prompt, done in
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = false
        panel.prompt = prompt
        panel.begin { result in
            let path = result == .OK ? panel.url?.path : nil
            Task { @MainActor in done(path) }
        }
    }

    public var pickFile: @MainActor (_ prompt: String, _ done: @escaping @MainActor (String?) -> Void) -> Void = { prompt, done in
        let panel = NSOpenPanel()
        panel.canChooseDirectories = false
        panel.canChooseFiles = true
        panel.allowsMultipleSelection = false
        panel.message = prompt
        panel.begin { result in
            let path = result == .OK ? panel.url?.path : nil
            Task { @MainActor in done(path) }
        }
    }

    public var readClipboard: @MainActor () -> String? = { NSPasteboard.general.string(forType: .string) }
    public var reveal: @MainActor (URL) -> Void = { NSWorkspace.shared.activateFileViewerSelecting([$0]) }
    public var quit: @MainActor () -> Void = { RunLoop.main.perform { MainActor.assumeIsolated { NSApp.terminate(nil) } } }
    public var restart: (@MainActor () -> Void)?
    public var dataDir: @MainActor () -> String? = { nil }
    public var home: String = NSHomeDirectory()

    public init() {}
}

extension SettingsModel {
    func wireSetup() {
        channels.intake["ccm:telegram-state"] = { [weak telegram] v in telegram?.intake(v) ?? TelePairing.scrub(v) }
        channels.intake["ccm:remote-guest"] = { GuestLink.scrub($0) }
    }

    func attachSetup(_ hub: ChannelHub?) {
        for desk in [accounts.desk, github.desk, telegram.desk, remote.desk] { desk.hub = hub }
        remote.pairing.hub = hub
        restore.hub = hub
        bug.hub = hub
        access.hub = hub
        bridge.hub = hub
        hub?.listen { [weak self] event in
            guard let self, let hub, self.hub === hub else { return }
            self.accounts.handle(event)
            self.telegram.handle(event)
            self.remote.handle(event)
            self.handlePhone(event)
        }
    }

    func handlePhone(_ event: ChannelEvent) {
        guard event.name == ChannelEventBridge.phoneEvent, channels.loaded("ccm:phone-state"), case .object = event.payload["state"] else { return }
        channels.put("ccm:phone-state", event.payload["state"] ?? .null)
    }

    func enterSetup(_ page: SettingsPage) {
        switch page {
        case .telegram: telegram.enter()
        case .remote: remoteLeaveDeferred = false
        default: break
        }
    }

    func leaveSetup(_ page: SettingsPage) {
        switch page {
        case .agents:
            accounts.leave()
            bridge.leave()
            github.leave()
        case .about:
            restore.leave()
            bug.leave()
            access.leave()
        case .telegram:
            if dialog != .telegram { telegram.leave() }
        case .remote:
            if dialog == .pairPhone {
                remoteLeaveDeferred = true
            } else {
                remote.leave()
            }
        default: break
        }
    }

    public func dropAsks() -> Bool {
        if access.asking {
            access.dropAsk()
            return true
        }
        if bug.preview != nil {
            bug.close()
            return true
        }
        if restore.preview != nil {
            restore.cancel()
            return true
        }
        guard remote.asking != nil || telegram.asking != nil || accounts.removing != nil else { return false }
        remote.dropAsk()
        telegram.dropAsk()
        accounts.dropRemove()
        return true
    }

    func openLink(_ raw: String) {
        if let url = URL(string: raw) { doors.open(url) }
    }

    func pickPushFiles() {
        let remote = remote
        guard remote.desk.idle else { return }
        let mine = remote.desk.epoch
        doors.pickFile(L.s("m4b.push.pickGs")) { [weak self] google in
            guard let google, let self, remote.desk.epoch == mine else { return }
            self.doors.pickFile(L.s("m4b.push.pickSa")) { account in
                guard let account, remote.desk.epoch == mine else { return }
                Task { await remote.setupPush(PushFiles(googleServices: google, serviceAccount: account)) }
            }
        }
    }

    func pickRouteFolder() {
        doors.pickFolder(L.s("m4.tele.route.pick")) { [weak self] path in
            if let path { self?.telegram.choose(project: path) }
        }
    }
}
