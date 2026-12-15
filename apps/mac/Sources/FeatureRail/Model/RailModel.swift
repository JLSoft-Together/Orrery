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
    public private(set) var iconRows: [RailIconRow] = []
    public private(set) var width: CGFloat
    public private(set) var selection = RailSelect()
    public internal(set) var peek: RailPeek?
    public internal(set) var peekY: CGFloat = 0
    public var rename = AliasEdit()
    @ObservationIgnored private var titles: [SessionRef: TerminalSession] = [:]
    @ObservationIgnored private let defaults: UserDefaults
    @ObservationIgnored private let gitFiles: GitFileCache?
    @ObservationIgnored private var rawWidth: CGFloat
    @ObservationIgnored var inputs: [RailMachineInput] = []
    @ObservationIgnored var lastNow = Date()
    @ObservationIgnored private var base = RailTree(machines: [], waitingCount: 0, taskCount: 0)
    @ObservationIgnored private var coreFacts: CoreRailFacts?
    @ObservationIgnored var hoverTask: Task<Void, Never>?

    public init(defaults: UserDefaults = .standard, gitFiles: GitFileCache? = GitFileCache()) {
        self.defaults = defaults
        self.gitFiles = gitFiles
        collapsed = Set(defaults.stringArray(forKey: Self.prefKey) ?? [])
        let stored = defaults.object(forKey: RailWidth.key) as? Double
        let w = RailWidth.settle(stored.map { CGFloat($0) } ?? RailWidth.standard)
        width = w
        rawWidth = w
    }

    public var mode: RailWidthMode { RailWidth.mode(for: width) }

    public func toggle(_ id: String) {
        let key = rows.first { $0.id == id }?.foldKey ?? id
        if collapsed.contains(key) { collapsed.remove(key) } else { collapsed.insert(key) }
        defaults.set(Array(collapsed).sorted(), forKey: Self.prefKey)
        rows = RailFlatten.rows(tree, collapsed: collapsed)
        iconRows = RailIcons.rows(tree, collapsed: collapsed)
    }

    public func update(
        _ inputs: [RailMachineInput], noBranch: String, now: Date = Date(), worktrees: WorktreeTable? = nil,
        pins: Set<String> = [], favorites: Set<String> = [], pinOrder: [String] = []
    ) {
        self.inputs = inputs
        lastNow = now
        var sessions: [SessionRef: TerminalSession] = [:]
        for i in inputs { for t in i.state.terminals.values { sessions[SessionRef(machine: i.info.id, id: t.id)] = t } }
        titles = sessions
        let valid = Set(sessions.keys)
        if !selection.refs.isSubset(of: valid) { selection.prune(keeping: valid) }
        refreshPeek()
        base = RailTree.build(inputs, noBranch: noBranch, now: now, gitFile: gitFiles?.contents, worktrees: worktrees, pins: pins, favorites: favorites, pinOrder: pinOrder)
        republish()
    }

    public func setCore(_ facts: CoreRailFacts?) {
        guard facts != coreFacts else { return }
        coreFacts = facts
        republish()
    }

    private func republish() {
        let next = CoreRailOverlay.apply(base, facts: coreFacts)
        guard next != tree || rows.isEmpty else { return }
        tree = next
        rows = RailFlatten.rows(next, collapsed: collapsed)
        iconRows = RailIcons.rows(next, collapsed: collapsed)
    }

    public func beginRename(_ ref: SessionRef) {
        rename.begin(ref, current: titles[ref]?.displayName ?? "")
    }

    public func endRename() -> (SessionRef, String?)? {
        let ref = rename.ref
        return rename.finish(ref.flatMap { titles[$0] })
    }

    public func resize(by delta: CGFloat) {
        rawWidth = RailWidth.clamp(rawWidth + delta)
        apply(RailWidth.settle(rawWidth))
    }

    public func resetWidth() {
        rawWidth = RailWidth.standard
        apply(RailWidth.standard)
    }

    private func apply(_ w: CGFloat) {
        guard w != width else { return }
        width = w
        defaults.set(Double(w), forKey: RailWidth.key)
    }

    public var sessionOrder: [SessionRef] { rows.filter(\.isSession).compactMap(\.session) }

    public var bulkRefs: [SessionRef] {
        selection.count > 1 ? selection.ordered(in: sessionOrder) : []
    }

    public func toggleSelect(_ ref: SessionRef) { selection.toggle(ref) }
    public func rangeSelect(_ ref: SessionRef) { selection.range(to: ref, in: sessionOrder) }
    public func clearSelection() { if !selection.isEmpty { selection.clear() } }
}
