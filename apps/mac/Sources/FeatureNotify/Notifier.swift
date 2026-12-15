import Foundation
import UserNotifications
import OrreryBridge
import OrreryUI

public struct OutgoingNotification: Sendable, Equatable {
    public var id: String
    public var thread: String
    public var title: String
    public var body: String
    public var machine: String
    public var session: String
    public var urgent: Bool
    public var viewChanges: Bool = false
    public var reply: Bool = false

    public static func make(_ e: NotifyEvent, coalesced: Int, now: Date = Date()) -> OutgoingNotification {
        var n = base(e, coalesced: coalesced, now: now)
        n.viewChanges = e.kind == .done && e.session.isLocal
        n.reply = e.kind == .waiting && e.session.isLocal
        return n
    }

    static func base(_ e: NotifyEvent, coalesced: Int, now: Date) -> OutgoingNotification {
        let head = L.s("notify.kind.\(e.kind.rawValue)")
        var body = [head, e.detail].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: ": ")
        if coalesced > 0 { body += "\n" + L.f("notify.more", coalesced) }
        let urgent = e.kind.bypassesLimit
        let ref = "\(e.session.machine)/\(e.session.id)"
        return OutgoingNotification(
            id: urgent ? "security:\(ref):\(Int(now.timeIntervalSince1970 * 1000))" : "session:\(ref)",
            thread: urgent ? "security" : "project:\(e.project)",
            title: "\(Format.lastPathComponent(e.project) ?? e.project): \(e.title)", body: String(body.prefix(240)),
            machine: e.session.machine, session: e.session.id, urgent: urgent
        )
    }
}

public protocol NotificationPoster: Sendable {
    func post(_ n: OutgoingNotification) async
}

public actor RecordingPoster: NotificationPoster {
    public private(set) var posted: [OutgoingNotification] = []

    public init() {}

    public func post(_ n: OutgoingNotification) async {
        posted.append(n)
    }
}

@MainActor
public final class Notifier {
    private var tracker = NotifyTracker()
    private var policy: NotifyPolicy
    private let poster: any NotificationPoster
    public var enabled: () -> Bool
    public var appActive: () -> Bool

    public init(poster: any NotificationPoster, policy: NotifyPolicy = NotifyPolicy(), enabled: @escaping () -> Bool = { true }, appActive: @escaping () -> Bool = { false }) {
        self.poster = poster
        self.policy = policy
        self.enabled = enabled
        self.appActive = appActive
    }

    @discardableResult
    public func observe(_ inputs: [NotifyInput], now: Date = Date()) -> [OutgoingNotification] {
        let events = tracker.events(inputs)
        guard enabled(), !appActive() else { return [] }
        var out: [OutgoingNotification] = []
        for e in events {
            if case .deliver(let ev, let n) = policy.decide(e, now: now) { out.append(.make(ev, coalesced: n, now: now)) }
        }
        let poster = self.poster
        for n in out { Task { await poster.post(n) } }
        return out
    }
}

public final class UserNotificationPoster: NSObject, NotificationPoster, UNUserNotificationCenterDelegate, @unchecked Sendable {
    public static let category = "orrery.session"
    public static let doneCategory = "orrery.done"
    public static let openAction = "orrery.open"
    public static let changesAction = "orrery.changes"
    public static let waitingCategory = "orrery.waiting"
    public static let replyAction = "orrery.reply"
    public static let noticeCategory = "orrery.notice"

    private let onOpen: @MainActor @Sendable (SessionRef, Bool) -> Void
    public var onReply: (@MainActor @Sendable (SessionRef, String) -> Void)?
    public var onNoticeAction: (@MainActor @Sendable (String) -> Void)?
    private let lock = NSLock()
    private var asked = false

    public init(onOpen: @escaping @MainActor @Sendable (SessionRef, Bool) -> Void) {
        self.onOpen = onOpen
        super.init()
        let center = UNUserNotificationCenter.current()
        center.delegate = self
        let open = UNNotificationAction(identifier: Self.openAction, title: L.s("notify.open"), options: [.foreground])
        let changes = UNNotificationAction(identifier: Self.changesAction, title: L.s("notify.viewChanges"), options: [.foreground])
        let reply = UNTextInputNotificationAction(
            identifier: Self.replyAction, title: L.s("notify.reply"), options: [], textInputButtonTitle: L.s("notify.reply.send"), textInputPlaceholder: L.s("notify.reply.placeholder")
        )
        center.setNotificationCategories([
            UNNotificationCategory(identifier: Self.category, actions: [open], intentIdentifiers: []),
            UNNotificationCategory(identifier: Self.doneCategory, actions: [open, changes], intentIdentifiers: []),
            UNNotificationCategory(identifier: Self.waitingCategory, actions: [reply, open], intentIdentifiers: []),
            UNNotificationCategory(identifier: Self.noticeCategory, actions: [], intentIdentifiers: []),
        ])
    }

    public func post(_ n: OutgoingNotification) async {
        let center = UNUserNotificationCenter.current()
        if !takeAsk() {
            _ = try? await center.requestAuthorization(options: [.alert, .sound])
        }
        let settings = await center.notificationSettings()
        guard settings.authorizationStatus == .authorized || settings.authorizationStatus == .provisional else { return }
        let content = UNMutableNotificationContent()
        content.title = n.title
        content.body = n.body
        content.threadIdentifier = n.thread
        content.categoryIdentifier = n.reply ? Self.waitingCategory : n.viewChanges ? Self.doneCategory : Self.category
        if n.urgent {
            content.interruptionLevel = .timeSensitive
            content.sound = .default
        }
        content.userInfo = ["machine": n.machine, "session": n.session]
        try? await center.add(UNNotificationRequest(identifier: n.id, content: content, trigger: nil))
    }

    private func takeAsk() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        let was = asked
        asked = true
        return was
    }

    public func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse) async {
        let info = response.notification.request.content.userInfo
        let action = response.actionIdentifier
        if let link = info["notice"] as? String {
            await onNoticeAction?(action.hasPrefix("notice:") ? String(action.dropFirst(7)) : link)
            return
        }
        if action == Self.replyAction, let text = (response as? UNTextInputNotificationResponse)?.userText,
           let machine = info["machine"] as? String, let session = info["session"] as? String {
            let ref = SessionRef(machine: machine, id: session)
            let clean = NoticeReplyText.clean(text)
            if !clean.isEmpty, ref.isLocal { await onReply?(ref, clean) }
            return
        }
        guard action == UNNotificationDefaultActionIdentifier || action == Self.openAction || action == Self.changesAction,
              let machine = info["machine"] as? String, let session = info["session"] as? String else { return }
        let ref = SessionRef(machine: machine, id: session)
        await onOpen(ref, action == Self.changesAction)
    }
}
