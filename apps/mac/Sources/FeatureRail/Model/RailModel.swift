import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class RailModel {
    public static let prefKey = "ccm.mac.rail.collapsed.v2"

    public private(set) var collapsed: Set<String>
    public private(set) var tree = RailTree(machines: [], waitingCount: 0, taskCount: 0)
    public private(set) var rows: [RailRow] = []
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

    public func update(_ inputs: [RailMachineInput], noBranch: String, now: Date = Date(), worktrees: WorktreeTable? = nil) {
        let next = RailTree.build(inputs, noBranch: noBranch, now: now, gitFile: gitFiles?.contents, worktrees: worktrees)
        guard next != tree || rows.isEmpty else { return }
        tree = next
        rows = RailFlatten.rows(next, collapsed: collapsed)
    }
}

public struct RailActions {
    public var openSession: (SessionRef) -> Void
    public var search: () -> Void
    public var inbox: () -> Void
    public var settings: () -> Void
    public var help: () -> Void

    public init(openSession: @escaping (SessionRef) -> Void, search: @escaping () -> Void, inbox: @escaping () -> Void, settings: @escaping () -> Void, help: @escaping () -> Void) {
        self.openSession = openSession
        self.search = search
        self.inbox = inbox
        self.settings = settings
        self.help = help
    }
}
