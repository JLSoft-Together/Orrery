import Foundation
import UserNotifications
import OrreryUI

public enum NotificationText {
    public static let maxLength = 120

    private static let rules: [(NSRegularExpression, String)] = [
        (regex(#"\b(sk-|gh[pousr]_|github_pat_|xox[bp]-|AKIA)[A-Za-z0-9_\-]{8,}"#), "$1****"),
        (regex(#"\b(Bearer)\s+[A-Za-z0-9._\-]{12,}"#, options: [.caseInsensitive]), "$1 ****"),
        (regex(#"\b([A-Za-z0-9_]*(?:token|secret|password|passwd|api_?key|access_?key|private_?key|credential)[A-Za-z0-9_]*)\s*[=:]\s*\S+"#, options: [.caseInsensitive]), "$1=****"),
    ]

    private static func regex(_ pattern: String, options: NSRegularExpression.Options = []) -> NSRegularExpression {
        try! NSRegularExpression(pattern: pattern, options: options)
    }

    public static func mask(_ text: String) -> String {
        var out = text
        for (rule, template) in rules {
            out = rule.stringByReplacingMatches(in: out, range: NSRange(out.startIndex..., in: out), withTemplate: template)
        }
        return out
    }

    public static func sanitize(_ text: String, max: Int = maxLength) -> String {
        let flat = mask(text).split(whereSeparator: \.isWhitespace).joined(separator: " ")
        let scalars = flat.unicodeScalars.filter { !CharacterSet.controlCharacters.contains($0) }
        let clean = String(String.UnicodeScalarView(scalars))
        guard clean.count > max else { return clean }
        return String(clean.prefix(max - 1)) + "…"
    }
}

public struct NoticeReplySpec: Sendable, Equatable {
    public var paneKey: String
    public var itemId: String
    public var stamp: String
    public var placeholder: String
    public var sendLabel: String

    public init(paneKey: String, itemId: String, stamp: String, placeholder: String, sendLabel: String) {
        self.paneKey = paneKey
        self.itemId = itemId
        self.stamp = stamp
        self.placeholder = placeholder
        self.sendLabel = sendLabel
    }
}

public struct NoticeReplyRequest: Sendable, Equatable {
    public var paneKey: String
    public var itemId: String
    public var stamp: String
    public var text: String
}

public struct CategoryRegistry: Sendable {
    public static let capacity = 32
    public private(set) var order: [String] = []

    public init() {}

    @discardableResult
    public mutating func touch(_ id: String) -> [String] {
        order.removeAll { $0 == id }
        order.append(id)
        guard order.count > Self.capacity else { return [] }
        let evicted = Array(order.prefix(order.count - Self.capacity))
        order.removeFirst(evicted.count)
        return evicted
    }
}

public struct NoticePlan {
    public var identifier: String
    public var category: UNNotificationCategory?
    public var content: UNMutableNotificationContent
}

public enum NoticePlanner {
    public static let replyAction = "orrery.notice.reply"
    public static let actionPrefix = "notice:"
    public static let maxActions = 4

    public static func foreground(_ id: String) -> Bool {
        !(id.hasPrefix("agent-monitor://menu") || id.hasPrefix("agent-monitor://snooze"))
    }

    public static func showsInFront(_ link: String?) -> Bool {
        guard let link, link.hasPrefix("agent-monitor://focus?") else { return false }
        return URLComponents(string: link)?.queryItems?.contains { $0.name == "test" && $0.value == "1" } ?? false
    }

    public static func plan(_ n: CoreNotice) -> NoticePlan {
        let limit = n.reply == nil ? maxActions : maxActions - 1
        var actions: [UNNotificationAction] = n.actions.prefix(limit).map {
            UNNotificationAction(identifier: actionPrefix + $0.id, title: $0.label, options: foreground($0.id) ? [.foreground] : [])
        }
        if let r = n.reply {
            actions.append(UNTextInputNotificationAction(identifier: replyAction, title: L.s("notify.reply"), options: [], textInputButtonTitle: r.sendLabel, textInputPlaceholder: r.placeholder))
        }
        let category: UNNotificationCategory? = actions.isEmpty && n.dismiss == nil ? nil : UNNotificationCategory(
            identifier: n.category, actions: actions, intentIdentifiers: [], options: n.dismiss == nil ? [] : [.customDismissAction]
        )
        let content = UNMutableNotificationContent()
        content.title = NotificationText.sanitize(n.title)
        content.body = NotificationText.sanitize(n.body)
        content.categoryIdentifier = category == nil ? UserNotificationPoster.noticeCategory : n.category
        if !n.silent { content.sound = .default }
        var info: [String: String] = ["notice": n.link ?? ""]
        if let d = n.dismiss { info["dismiss"] = d }
        if let r = n.reply {
            info["pane"] = r.paneKey
            info["item"] = r.itemId
            info["stamp"] = r.stamp
        }
        content.userInfo = info
        return NoticePlan(identifier: n.identifier, category: category, content: content)
    }
}
