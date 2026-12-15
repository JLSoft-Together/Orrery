import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class RailModel {
    public static let prefKey = "ccm.mac.rail.collapsed.v2"

    public private(set) var collapsed: Set<String>
    public private(set) var tree = RailTree(machines: [], waitingCount: 0, taskCount: 0)
    public private(set) var rows: [RailRow] = []
    public var rename = AliasEdit()
    @ObservationIgnored private var titles: [SessionRef: TerminalSession] = [:]
    @ObservationIgnored private let defaults: UserDefaults
    @ObservationIgnored private let gitFiles: GitFileCache?

    public init(defaults: UserDefaults = .standard, gitFiles: GitFileCache? = GitFileCache()) {
        self.defaults = defaults
        self.gitFiles = gitFiles
        collapsed = Set(defaults.stringArray(forKey: Self.prefKey) ?? [])
    }

    public func toggle(_ id: String) {
        let key = rows.first { $0.id == id }?.foldKey ?? id
        if collapsed.contains(key) { collapsed.remove(key) } else { collapsed.insert(key) }
        defaults.set(Array(collapsed).sorted(), forKey: Self.prefKey)
        rows = RailFlatten.rows(tree, collapsed: collapsed)
    }

    public func update(
        _ inputs: [RailMachineInput], noBranch: String, now: Date = Date(), worktrees: WorktreeTable? = nil,
        pins: Set<String> = [], favorites: Set<String> = []
    ) {
        var sessions: [SessionRef: TerminalSession] = [:]
        for i in inputs { for t in i.state.terminals.values { sessions[SessionRef(machine: i.info.id, id: t.id)] = t } }
        titles = sessions
        let next = RailTree.build(inputs, noBranch: noBranch, now: now, gitFile: gitFiles?.contents, worktrees: worktrees, pins: pins, favorites: favorites)
        guard next != tree || rows.isEmpty else { return }
        tree = next
        rows = RailFlatten.rows(next, collapsed: collapsed)
    }

    public func beginRename(_ ref: SessionRef) {
        rename.begin(ref, current: titles[ref]?.displayName ?? "")
    }

    public func endRename() -> (SessionRef, String?)? {
        let ref = rename.ref
        return rename.finish(ref.flatMap { titles[$0] })
    }
}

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

    public init(
        openSession: @escaping (SessionRef) -> Void, search: @escaping () -> Void, inbox: @escaping () -> Void,
        orbit: @escaping () -> Void = {}, settings: @escaping () -> Void, help: @escaping () -> Void,
        sessionMenu: @escaping (SessionRef) -> [MenuEntry] = { _ in [] }, projectMenu: @escaping (SessionRef) -> [MenuEntry] = { _ in [] },
        rename: @escaping (SessionRef, String?) -> Void = { _, _ in }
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
    }
}
