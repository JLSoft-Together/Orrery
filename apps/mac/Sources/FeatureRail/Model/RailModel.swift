import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class RailModel {
    public static let prefKey = "ccm.mac.rail.collapsed.v1"

    public private(set) var collapsed: Set<String>
    public private(set) var tree = RailTree(machines: [], waitingCount: 0, taskCount: 0)
    public private(set) var rows: [RailRow] = []
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        collapsed = Set(defaults.stringArray(forKey: Self.prefKey) ?? [])
    }

    public func toggle(_ id: String) {
        let key = RailFlatten.foldKey(id)
        if collapsed.contains(key) { collapsed.remove(key) } else { collapsed.insert(key) }
        defaults.set(Array(collapsed).sorted(), forKey: Self.prefKey)
        rows = RailFlatten.rows(tree, collapsed: collapsed)
    }

    public func update(_ state: MonitorState, machine: String, online: Bool, noBranch: String, now: Date = Date()) {
        let next = RailTree.build(state, machine: machine, online: online, noBranch: noBranch, now: now)
        guard next != tree || rows.isEmpty else { return }
        tree = next
        rows = RailFlatten.rows(next, collapsed: collapsed)
    }
}

public struct RailActions {
    public var openSession: (String) -> Void
    public var search: () -> Void
    public var inbox: () -> Void
    public var settings: () -> Void
    public var help: () -> Void

    public init(openSession: @escaping (String) -> Void, search: @escaping () -> Void, inbox: @escaping () -> Void, settings: @escaping () -> Void, help: @escaping () -> Void) {
        self.openSession = openSession
        self.search = search
        self.inbox = inbox
        self.settings = settings
        self.help = help
    }
}
