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

    public static func make(_ e: NotifyEvent, coalesced: Int) -> OutgoingNotification {
        let head = L.s("notify.kind.\(e.kind.rawValue)")
        var body = [head, e.detail].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: ": ")
        if coalesced > 0 { body += "\n" + L.f("notify.more", coalesced) }
        return OutgoingNotification(
            id: "session:\(e.session.machine)/\(e.session.id)", thread: "project:\(e.project)",
            title: "\(Format.lastPathComponent(e.project) ?? e.project): \(e.title)", body: String(body.prefix(240)),
            machine: e.session.machine, session: e.session.id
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
            if case .deliver(let ev, let n) = policy.decide(e, now: now) { out.append(.make(ev, coalesced: n)) }
        }
        let poster = self.poster
        for n in out { Task { await poster.post(n) } }
        return out
    }
}

public final class UserNotificationPoster: NSObject, NotificationPoster, UNUserNotificationCenterDelegate, @unchecked Sendable {
    public static let category = "orrery.session"
    public static let openAction = "orrery.open"

    private let onOpen: @MainActor @Sendable (SessionRef) -> Void
    private let lock = NSLock()
    private var asked = false

    public init(onOpen: @escaping @MainActor @Sendable (SessionRef) -> Void) {
        self.onOpen = onOpen
        super.init()
        let center = UNUserNotificationCenter.current()
        center.delegate = self
        let open = UNNotificationAction(identifier: Self.openAction, title: L.s("notify.open"), options: [.foreground])
        center.setNotificationCategories([UNNotificationCategory(identifier: Self.category, actions: [open], intentIdentifiers: [])])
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
        content.categoryIdentifier = Self.category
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
        guard action == UNNotificationDefaultActionIdentifier || action == Self.openAction,
              let machine = info["machine"] as? String, let session = info["session"] as? String else { return }
        let ref = SessionRef(machine: machine, id: session)
        await onOpen(ref)
    }
}
