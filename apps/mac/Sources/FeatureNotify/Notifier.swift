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
    public var adopt: Bool = false
    public var replaces: [String] = []

    public static func make(_ e: NotifyEvent, coalesced: Int, now: Date = Date()) -> OutgoingNotification {
        var n = base(e, coalesced: coalesced, now: now)
        n.viewChanges = e.kind == .done && e.session.isLocal
        n.adopt = e.external && e.kind == .waiting && e.session.isLocal
        n.reply = e.kind == .waiting && e.session.isLocal && !n.adopt
        return n
    }

    static func base(_ e: NotifyEvent, coalesced: Int, now: Date) -> OutgoingNotification {
        let head = L.s("notify.kind.\(e.kind.rawValue)")
        var body = NotificationText.sanitize([head, e.detail].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: ": "))
        if coalesced > 0 { body += "\n" + L.f("notify.more", coalesced) }
        let urgent = e.kind.bypassesLimit
        let ref = "\(e.session.machine)/\(e.session.id)"
        return OutgoingNotification(
            id: urgent ? "security:\(ref):\(Int(now.timeIntervalSince1970 * 1000))" : "session:\(ref)",
            thread: urgent ? "security" : "project:\(e.project)",
            title: NotificationText.sanitize("\(Format.lastPathComponent(e.project) ?? e.project): \(e.title)"), body: body,
            machine: e.session.machine, session: e.session.id, urgent: urgent
        )
    }

    public static func group(_ g: NotifyGroup, lead: SessionRef, replacing members: [SessionRef]) -> OutgoingNotification {
        var parts: [String] = []
        if g.done > 0 { parts.append(L.f("notify.group.done", g.done)) }
        if g.waiting > 0 { parts.append(L.f(g.waiting == 1 ? "notify.group.waiting.one" : "notify.group.waiting", g.waiting)) }
        let names = g.namesMore > 0 ? g.namesShown + L.f("notify.group.more", g.namesMore) : g.namesShown
        var n = OutgoingNotification(
            id: g.tag, thread: "group", title: NotificationText.sanitize(parts.joined(separator: ", ")), body: NotificationText.sanitize(names),
            machine: lead.machine, session: lead.id, urgent: false
        )
        n.replaces = members.map { "session:\($0.machine)/\($0.id)" }
        return n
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
    private var group: NotifyGroup?
    private var groupRefs: [String: SessionRef] = [:]
    private var deferred: [NotifyEvent] = []
    private var release: Task<Void, Never>?
    private let poster: any NotificationPoster
    private var tail: Task<Void, Never>?
    private let postTimeout: Duration
    public var enabled: () -> Bool
    public var appActive: () -> Bool
    public var groupEnabled: () -> Bool
    public var levelAllows: (NotifyEvent) -> Bool
    public var chime: () -> Void = {}
    public var onAdopt: (@MainActor (SessionRef) -> Void)?

    public init(poster: any NotificationPoster, policy: NotifyPolicy = NotifyPolicy(), enabled: @escaping () -> Bool = { true }, appActive: @escaping () -> Bool = { false }, groupEnabled: @escaping () -> Bool = { true }, levelAllows: @escaping (NotifyEvent) -> Bool = { _ in true }, postTimeout: Duration = .seconds(5)) {
        self.poster = poster
        self.postTimeout = postTimeout
        self.policy = policy
        self.enabled = enabled
        self.appActive = appActive
        self.groupEnabled = groupEnabled
        self.levelAllows = levelAllows
        (poster as? UserNotificationPoster)?.onAdopt = { [weak self] ref in self?.onAdopt?(ref) }
    }

    @discardableResult
    public func observe(_ inputs: [NotifyInput], now: Date = Date()) -> [OutgoingNotification] {
        let events = tracker.events(inputs)
        deferred.removeAll { tracker.status(of: $0.session) != .waiting }
        expireGroup(now: now)
        let banner = enabled() && !appActive()
        if events.contains(where: { $0.kind == .waiting || ($0.kind == .security && !banner) }) { chime() }
        guard banner else { return [] }
        var out: [OutgoingNotification] = []
        let useGroup = groupEnabled()
        for e in events {
            guard case .deliver(let ev, let n) = policy.decide(e, now: now) else {
                if e.kind == .waiting { deferred.append(e) }
                continue
            }
            guard levelAllows(ev) else { continue }
            if useGroup, let g = grouped(ev, now: now) {
                if ev.kind == .waiting, ev.session.isLocal { out.append(.make(ev, coalesced: n, now: now)) }
                out.append(g)
            } else {
                out.append(.make(ev, coalesced: n, now: now))
            }
        }
        enqueue(out)
        scheduleRelease(now: now)
        return out
    }

    @discardableResult
    func releaseHeld(now: Date) -> [OutgoingNotification] {
        guard enabled(), !appActive() else {
            deferred = []
            return []
        }
        var out: [OutgoingNotification] = []
        var still: [NotifyEvent] = []
        for e in deferred where levelAllows(e) {
            if policy.release(e, now: now) {
                out.append(.make(e, coalesced: 0, now: now))
            } else {
                still.append(e)
            }
        }
        deferred = still
        enqueue(out)
        scheduleRelease(now: now)
        return out
    }

    private func scheduleRelease(now: Date) {
        release?.cancel()
        release = nil
        guard let wait = deferred.map({ policy.wait($0.project, now: now) }).min() else { return }
        release = Task { [weak self] in
            try? await Task.sleep(for: .seconds(wait + 0.05))
            guard !Task.isCancelled else { return }
            self?.releaseHeld(now: Date())
        }
    }

    var hasGroup: Bool { group != nil || !groupRefs.isEmpty }

    public func flush() async {
        await tail?.value
    }

    private func enqueue(_ out: [OutgoingNotification]) {
        guard !out.isEmpty else { return }
        let poster = self.poster
        let timeout = postTimeout
        let previous = tail
        tail = Task {
            await previous?.value
            for n in out { await BoundedPost.run(n, via: poster, timeout: timeout) }
        }
    }

    private func expireGroup(now: Date) {
        guard let g = group, now.timeIntervalSince1970 * 1000 - g.startedAtMs > NotifyGroup.windowMs else { return }
        group = nil
        groupRefs = [:]
    }

    private func grouped(_ e: NotifyEvent, now: Date) -> OutgoingNotification? {
        guard e.kind == .done || e.kind == .waiting else { return nil }
        let key = "\(e.session.machine)/\(e.session.id)"
        let g = NotifyGroup.join(group, atMs: now.timeIntervalSince1970 * 1000, member: NotifyGroupMember(id: key, name: e.title, waiting: e.kind == .waiting))
        group = g
        groupRefs[key] = e.session
        groupRefs = groupRefs.filter { ref in g.members.contains { $0.id == ref.key } }
        guard g.merged, let lead = g.leadId.flatMap({ groupRefs[$0] }) else { return nil }
        let replaced = g.members.compactMap { m in groupRefs[m.id].flatMap { m.waiting && $0.isLocal ? nil : $0 } }
        return .group(g, lead: lead, replacing: replaced)
    }
}

public final class UserNotificationPoster: NSObject, NotificationPoster, UNUserNotificationCenterDelegate, @unchecked Sendable {
    public typealias ReplyTask = Task<String?, Never>
    public static let category = "orrery.session"
    public static let doneCategory = "orrery.done"
    public static let openAction = "orrery.open"
    public static let changesAction = "orrery.changes"
    public static let waitingCategory = "orrery.waiting"
    public static let replyAction = "orrery.reply"
    public static let noticeCategory = "orrery.notice"
    public static let externalCategory = "orrery.external"
    public static let adoptAction = "orrery.adopt"

    private let onOpen: @MainActor @Sendable (SessionRef, Bool) -> Void
    public var onReply: (@MainActor @Sendable (SessionRef, String) -> ReplyTask)?
    public var onAdopt: (@MainActor @Sendable (SessionRef) -> Void)?
    public var onNoticeAction: (@MainActor @Sendable (String) -> Void)?
    public var onNoticeReply: (@MainActor @Sendable (NoticeReplyRequest) -> ReplyTask)?
#if ORRERY_E2E
    public var capture: (@MainActor @Sendable (CapturedNotice) -> Void)?
#endif
    public var onAuthorization: (@MainActor @Sendable (Bool) -> Void)?
    private let lock = NSLock()
    private var baseCategories: [UNNotificationCategory] = []
    private var dynamic: [String: UNNotificationCategory] = [:]
    private var registry = CategoryRegistry()
    var notices: NoticeQueue?

    public init(onOpen: @escaping @MainActor @Sendable (SessionRef, Bool) -> Void) {
        self.onOpen = onOpen
        super.init()
        notices = NoticeQueue(
            deliver: { [weak self] in await self?.deliver(notice: $0) },
            remove: { [weak self] in self?.remove(tag: $0) }
        )
        let center = UNUserNotificationCenter.current()
        center.delegate = self
        let open = UNNotificationAction(identifier: Self.openAction, title: L.s("notify.open"), options: [.foreground])
        let changes = UNNotificationAction(identifier: Self.changesAction, title: L.s("notify.viewChanges"), options: [.foreground])
        let reply = UNTextInputNotificationAction(
            identifier: Self.replyAction, title: L.s("notify.reply"), options: [], textInputButtonTitle: L.s("notify.reply.send"), textInputPlaceholder: L.s("notify.reply.placeholder")
        )
        let adopt = UNNotificationAction(identifier: Self.adoptAction, title: L.s("adopt.open"), options: [.foreground])
        baseCategories = [
            UNNotificationCategory(identifier: Self.externalCategory, actions: [adopt, open], intentIdentifiers: []),
            UNNotificationCategory(identifier: Self.category, actions: [open], intentIdentifiers: []),
            UNNotificationCategory(identifier: Self.doneCategory, actions: [open, changes], intentIdentifiers: []),
            UNNotificationCategory(identifier: Self.waitingCategory, actions: [reply, open], intentIdentifiers: []),
            UNNotificationCategory(identifier: Self.noticeCategory, actions: [], intentIdentifiers: []),
        ]
        center.setNotificationCategories(Set(baseCategories))
    }

    func authorize() async -> Bool {
        let center = UNUserNotificationCenter.current()
        var status = await center.notificationSettings().authorizationStatus
        if status == .notDetermined {
            _ = try? await center.requestAuthorization(options: [.alert, .sound])
            status = await center.notificationSettings().authorizationStatus
        }
        let ok = status == .authorized || status == .provisional
        await onAuthorization?(ok)
        return ok
    }

    func register(_ category: UNNotificationCategory) async {
        let all: Set<UNNotificationCategory> = {
            lock.lock()
            defer { lock.unlock() }
            dynamic[category.identifier] = category
            for gone in registry.touch(category.identifier) { dynamic[gone] = nil }
            return Set(baseCategories + dynamic.values)
        }()
        UNUserNotificationCenter.current().setNotificationCategories(all)
    }

    public func post(_ n: OutgoingNotification) async {
#if ORRERY_E2E
        if let capture {
            await capture(CapturedNotice(n))
            return
        }
#endif
        let center = UNUserNotificationCenter.current()
        guard await authorize() else { return }
        if !n.replaces.isEmpty { center.removeDeliveredNotifications(withIdentifiers: n.replaces) }
        let content = UNMutableNotificationContent()
        content.title = n.title
        content.body = n.body
        content.threadIdentifier = n.thread
        content.categoryIdentifier = n.adopt ? Self.externalCategory : n.reply ? Self.waitingCategory : n.viewChanges ? Self.doneCategory : Self.category
        if n.urgent {
            content.interruptionLevel = .timeSensitive
            content.sound = .default
        }
        content.userInfo = ["machine": n.machine, "session": n.session]
        try? await center.add(UNNotificationRequest(identifier: n.id, content: content, trigger: nil))
    }

    public func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification) async -> UNNotificationPresentationOptions {
        NoticePlanner.showsInFront(notification.request.content.userInfo["notice"] as? String) ? [.banner, .list] : []
    }

    public func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse) async {
        _ = await route(
            action: response.actionIdentifier, info: response.notification.request.content.userInfo as? [String: String] ?? [:],
            text: (response as? UNTextInputNotificationResponse)?.userText
        )
    }

    @discardableResult
    public func route(action: String, info: [String: String], text input: String?) async -> ReplyTask? {
        if let link = info["notice"] {
            switch action {
            case UNNotificationDismissActionIdentifier:
                if let d = info["dismiss"], !d.isEmpty { await onNoticeAction?(d) }
            case NoticePlanner.replyAction:
                let text = NoticeReplyText.clean(input ?? "")
                if !text.isEmpty, let pane = info["pane"], let item = info["item"], let stamp = info["stamp"] {
                    return await onNoticeReply?(NoticeReplyRequest(paneKey: pane, itemId: item, stamp: stamp, text: text))
                }
            case _ where action.hasPrefix(NoticePlanner.actionPrefix):
                await onNoticeAction?(String(action.dropFirst(NoticePlanner.actionPrefix.count)))
            default:
                await onNoticeAction?(link)
            }
            return nil
        }
        if action == Self.replyAction, let input, let machine = info["machine"], let session = info["session"] {
            let ref = SessionRef(machine: machine, id: session)
            let clean = NoticeReplyText.clean(input)
            guard !clean.isEmpty, ref.isLocal else { return nil }
            return await onReply?(ref, clean)
        }
        if action == Self.adoptAction, let machine = info["machine"], let session = info["session"] {
            await onAdopt?(SessionRef(machine: machine, id: session))
            return nil
        }
        guard action == UNNotificationDefaultActionIdentifier || action == Self.openAction || action == Self.changesAction,
              let machine = info["machine"], let session = info["session"] else { return nil }
        let ref = SessionRef(machine: machine, id: session)
        await onOpen(ref, action == Self.changesAction)
        return nil
    }
}
