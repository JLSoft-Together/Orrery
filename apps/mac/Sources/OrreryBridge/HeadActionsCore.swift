import Foundation
@preconcurrency import OrreryFFI

public enum HeadActionKey: String, Sendable, CaseIterable {
    case attach, chat, turn, tools, worktree, split, phone, prompts

    init(_ d: HeadActionKeyDto) {
        switch d {
        case .attach: self = .attach
        case .chat: self = .chat
        case .turn: self = .turn
        case .tools: self = .tools
        case .worktree: self = .worktree
        case .split: self = .split
        case .phone: self = .phone
        case .prompts: self = .prompts
        }
    }
}

public struct HeadActions: Sendable, Equatable {
    public var pinned: [HeadActionKey]
    public var hidden: [HeadActionKey]
    public var menu: [HeadActionKey]

    public init(pinned: [HeadActionKey] = [], hidden: [HeadActionKey] = [], menu: [HeadActionKey] = []) {
        self.pinned = pinned
        self.hidden = hidden
        self.menu = menu
    }

    public static func plan(agent: Bool, attach: Bool = false, chat: Bool = false, turn: Bool = false, tools: Bool = false, phone: Bool? = nil, width: Double?) -> HeadActions {
        let ctx = HeadActionCtxDto(agent: agent, attach: attach, chat: chat, turn: turn, tools: tools, phone: phone)
        let d = OrreryFFI.headActionsPlan(ctx: ctx, width: width)
        return HeadActions(pinned: d.pinned.map(HeadActionKey.init), hidden: d.hidden.map(HeadActionKey.init), menu: d.menu.map(HeadActionKey.init))
    }
}
