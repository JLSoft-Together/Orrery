import Foundation
@preconcurrency import OrreryFFI

public struct NotifyGroupMember: Sendable, Equatable {
    public var id: String
    public var name: String
    public var waiting: Bool

    public init(id: String, name: String, waiting: Bool) {
        self.id = id
        self.name = name
        self.waiting = waiting
    }
}

public struct NotifyGroup: Sendable, Equatable {
    public var startedAtMs: Double
    public var members: [NotifyGroupMember]
    public var merged: Bool
    public var done: Int
    public var waiting: Int
    public var namesShown: String
    public var namesMore: Int
    public var tag: String
    public var leadId: String?

    public static var windowMs: Double { OrreryFFI.notifyGroupWindowMs() }

    public static func join(_ state: NotifyGroup?, atMs: Double, member: NotifyGroupMember) -> NotifyGroup {
        let before = state.map { s in
            NotifyGroupStateDto(startedAtMs: s.startedAtMs, members: s.members.map { NotifyGroupMemberDto(id: $0.id, name: $0.name, waiting: $0.waiting) })
        }
        let g = OrreryFFI.notifyGroupJoin(state: before, atMs: atMs, member: NotifyGroupMemberDto(id: member.id, name: member.name, waiting: member.waiting))
        return NotifyGroup(
            startedAtMs: g.state.startedAtMs,
            members: g.state.members.map { NotifyGroupMember(id: $0.id, name: $0.name, waiting: $0.waiting) },
            merged: g.merged, done: Int(g.done), waiting: Int(g.waiting),
            namesShown: g.namesShown, namesMore: Int(g.namesMore), tag: g.tag, leadId: g.leadId
        )
    }
}
