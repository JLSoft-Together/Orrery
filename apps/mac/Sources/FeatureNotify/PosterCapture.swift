#if ORRERY_E2E
import Foundation
import UserNotifications

public struct CapturedNotice: Sendable, Equatable {
    public var identifier: String
    public var actions: [String]
    public var info: [String: String]
    public var title: String
    public var body: String
    public var local: Bool

    public init(identifier: String, actions: [String], info: [String: String], title: String = "", body: String = "", local: Bool = false) {
        self.identifier = identifier
        self.actions = actions
        self.info = info
        self.title = title
        self.body = body
        self.local = local
    }

    init(_ plan: NoticePlan) {
        self.init(
            identifier: plan.identifier, actions: plan.category?.actions.map(\.identifier) ?? [],
            info: plan.content.userInfo as? [String: String] ?? [:], title: plan.content.title, body: plan.content.body
        )
    }

    init(_ n: OutgoingNotification) {
        self.init(
            identifier: n.id, actions: n.reply ? [UserNotificationPoster.replyAction, UserNotificationPoster.openAction] : [UserNotificationPoster.openAction],
            info: ["machine": n.machine, "session": n.session], title: n.title, body: n.body, local: true
        )
    }
}
#endif
