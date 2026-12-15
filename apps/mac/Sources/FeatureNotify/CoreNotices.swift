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

    public init(tag: String?, title: String, body: String, actions: [(id: String, label: String)] = [], link: String? = nil, silent: Bool = false) {
        self.tag = tag
        self.title = title
        self.body = body
        self.actions = actions
        self.link = link
        self.silent = silent
    }

    public static func == (a: CoreNotice, b: CoreNotice) -> Bool {
        a.tag == b.tag && a.title == b.title && a.body == b.body && a.link == b.link && a.silent == b.silent
            && a.actions.map(\.id) == b.actions.map(\.id) && a.actions.map(\.label) == b.actions.map(\.label)
    }

    public var identifier: String { tag.map { "notice:\($0)" } ?? "notice:\(UUID().uuidString)" }

    public var category: String {
        guard !actions.isEmpty else { return UserNotificationPoster.noticeCategory }
        let key = actions.map { "\($0.id)\u{1}\($0.label)" }.joined(separator: "\u{2}")
        var h: UInt64 = 1469598103934665603
        for b in key.utf8 { h = (h ^ UInt64(b)) &* 1099511628211 }
        return "\(UserNotificationPoster.noticeCategory).\(String(h, radix: 16))"
    }
}

extension UserNotificationPoster {
    public func post(notice: CoreNotice) async {
        let center = UNUserNotificationCenter.current()
        let settings = await center.notificationSettings()
        guard settings.authorizationStatus == .authorized || settings.authorizationStatus == .provisional else { return }
        if !notice.actions.isEmpty {
            let actions = notice.actions.prefix(4).map { UNNotificationAction(identifier: "notice:\($0.id)", title: $0.label, options: [.foreground]) }
            var all = await center.notificationCategories()
            all.insert(UNNotificationCategory(identifier: notice.category, actions: actions, intentIdentifiers: []))
            center.setNotificationCategories(all)
        }
        let content = UNMutableNotificationContent()
        content.title = notice.title
        content.body = String(notice.body.prefix(240))
        content.categoryIdentifier = notice.category
        if !notice.silent { content.sound = .default }
        content.userInfo = ["notice": notice.link ?? ""]
        try? await center.add(UNNotificationRequest(identifier: notice.identifier, content: content, trigger: nil))
    }

    public func withdraw(tag: String) {
        let id = "notice:\(tag)"
        let center = UNUserNotificationCenter.current()
        center.removeDeliveredNotifications(withIdentifiers: [id])
        center.removePendingNotificationRequests(withIdentifiers: [id])
    }
}
