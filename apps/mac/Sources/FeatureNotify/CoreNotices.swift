import Foundation
import UserNotifications
import OrreryBridge

public enum NoticeReplyText {
    public static let maxLength = 2000

    public static func clean(_ text: String) -> String {
        let normalized = text.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
        let line = normalized.split(separator: "\n", omittingEmptySubsequences: true).joined(separator: " ")
        let filtered = line.unicodeScalars.filter { !CharacterSet.controlCharacters.contains($0) }
        return String(String.UnicodeScalarView(filtered)).trimmingCharacters(in: .whitespaces).prefix(maxLength).description
    }
}

public struct CoreNotice: Sendable, Equatable {
    public var tag: String?
    public var title: String
    public var body: String
    public var actions: [(id: String, label: String)]
    public var link: String?
    public var silent: Bool
    public var reply: NoticeReplySpec?
    public var dismiss: String?

    public init(tag: String?, title: String, body: String, actions: [(id: String, label: String)] = [], link: String? = nil, silent: Bool = false, reply: NoticeReplySpec? = nil, dismiss: String? = nil) {
        self.tag = tag
        self.title = title
        self.body = body
        self.actions = actions
        self.link = link
        self.silent = silent
        self.reply = reply
        self.dismiss = dismiss
    }

    public static func == (a: CoreNotice, b: CoreNotice) -> Bool {
        a.tag == b.tag && a.title == b.title && a.body == b.body && a.link == b.link && a.silent == b.silent
            && a.reply == b.reply && a.dismiss == b.dismiss
            && a.actions.map(\.id) == b.actions.map(\.id) && a.actions.map(\.label) == b.actions.map(\.label)
    }

    public var identifier: String { tag.map { "notice:\($0)" } ?? "notice:\(UUID().uuidString)" }

    public var category: String {
        guard !actions.isEmpty || reply != nil || dismiss != nil else { return UserNotificationPoster.noticeCategory }
        var key = actions.map { "\($0.id)\u{1}\($0.label)" }.joined(separator: "\u{2}")
        if let r = reply { key += "\u{3}\(r.placeholder)\u{1}\(r.sendLabel)" }
        if dismiss != nil { key += "\u{4}" }
        var h: UInt64 = 1469598103934665603
        for b in key.utf8 { h = (h ^ UInt64(b)) &* 1099511628211 }
        let head = reply == nil ? UserNotificationPoster.noticeCategory : "\(UserNotificationPoster.noticeCategory).input"
        return "\(head).\(String(h, radix: 16))"
    }
}

extension UserNotificationPoster {
    public func post(notice: CoreNotice) {
        notices?.post(notice)
    }

    public func withdraw(tag: String) {
        notices?.withdraw(tag: tag)
    }

    func deliver(notice: CoreNotice) async {
#if ORRERY_E2E
        if let capture {
            await capture(CapturedNotice(NoticePlanner.plan(notice)))
            return
        }
#endif
        guard await authorize() else { return }
        let plan = NoticePlanner.plan(notice)
        if let category = plan.category { await register(category) }
        try? await UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: plan.identifier, content: plan.content, trigger: nil))
    }

    func remove(tag: String) {
#if ORRERY_E2E
        if capture != nil { return }
#endif
        let id = "notice:\(tag)"
        let center = UNUserNotificationCenter.current()
        center.removeDeliveredNotifications(withIdentifiers: [id])
        center.removePendingNotificationRequests(withIdentifiers: [id])
    }
}
