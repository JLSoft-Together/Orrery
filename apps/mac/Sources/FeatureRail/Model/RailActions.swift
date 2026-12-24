import Foundation
import OrreryBridge
import OrreryUI

public struct RailActions {
    public var openSession: (SessionRef) -> Void
    public var search: () -> Void
    public var inbox: () -> Void
    public var orbit: () -> Void
    public var settings: () -> Void
    public var help: () -> Void
    public var sessionMenu: (SessionRef) -> [MenuEntry]
    public var projectMenu: (SessionRef) -> [MenuEntry]
    public var rename: (SessionRef, String?) -> Void
    public var bulkMenu: ([SessionRef]) -> [MenuEntry]
    public var movePin: (SessionRef, SessionRef) -> Void
    public var mergeSession: (SessionRef, SessionRef) -> Void
    public var dropRejected: () -> Void
    public var adopt: (SessionRef) -> Void
    public var addProject: () -> Void
    public var machineMenu: (String) -> [MenuEntry]
    public var worktreeMenu: (RailRow) -> [MenuEntry]

    public init(
        openSession: @escaping (SessionRef) -> Void, search: @escaping () -> Void, inbox: @escaping () -> Void,
        orbit: @escaping () -> Void = {}, settings: @escaping () -> Void, help: @escaping () -> Void,
        sessionMenu: @escaping (SessionRef) -> [MenuEntry] = { _ in [] }, projectMenu: @escaping (SessionRef) -> [MenuEntry] = { _ in [] },
        rename: @escaping (SessionRef, String?) -> Void = { _, _ in },
        bulkMenu: @escaping ([SessionRef]) -> [MenuEntry] = { _ in [] },
        movePin: @escaping (SessionRef, SessionRef) -> Void = { _, _ in },
        mergeSession: @escaping (SessionRef, SessionRef) -> Void = { _, _ in },
        dropRejected: @escaping () -> Void = {},
        adopt: @escaping (SessionRef) -> Void = { _ in },
        addProject: @escaping () -> Void = {},
        machineMenu: @escaping (String) -> [MenuEntry] = { _ in [] },
        worktreeMenu: @escaping (RailRow) -> [MenuEntry] = { _ in [] }
    ) {
        self.openSession = openSession
        self.search = search
        self.inbox = inbox
        self.orbit = orbit
        self.settings = settings
        self.help = help
        self.sessionMenu = sessionMenu
        self.projectMenu = projectMenu
        self.rename = rename
        self.bulkMenu = bulkMenu
        self.movePin = movePin
        self.mergeSession = mergeSession
        self.dropRejected = dropRejected
        self.adopt = adopt
        self.addProject = addProject
        self.machineMenu = machineMenu
        self.worktreeMenu = worktreeMenu
    }
}
