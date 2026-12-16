import Foundation
import OrreryUI
@preconcurrency import OrreryFFI
import FeatureNotify

enum NoticeLinkRoute: Equatable {
    case web(URL)
    case core
    case reveal

    static func decide(_ link: String) -> NoticeLinkRoute {
        if LinkRouter.route(link) != nil { return .core }
        if let u = URL(string: link), let scheme = u.scheme?.lowercased(), ["http", "https"].contains(scheme) { return .web(u) }
        return .reveal
    }
}

enum NoticeMapping {
    static func notice(_ n: NoticeDto) -> CoreNotice {
        CoreNotice(
            tag: n.tag, title: n.title, body: n.body,
            actions: n.actions.map { (id: $0.id, label: $0.label) },
            link: n.link, silent: n.silent,
            reply: n.reply.map { NoticeReplySpec(paneKey: $0.paneKey, itemId: $0.itemId, stamp: $0.stamp, placeholder: $0.placeholder, sendLabel: $0.sendLabel) },
            dismiss: n.dismiss
        )
    }

    static func replyRefused() -> CoreNotice {
        CoreNotice(tag: nil, title: "Orrery", body: L.s("notify.reply.closed"))
    }
}
