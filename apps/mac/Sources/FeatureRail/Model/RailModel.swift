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
    public internal(set) var rows: [RailRow] = []
    public internal(set) var iconRows: [RailIconRow] = []
    public private(set) var width: CGFloat
    public internal(set) var selection = RailSelect()
    public internal(set) var filter = ""
    public internal(set) var filterDraft = ""
    public internal(set) var filterFocus = 0
    public internal(set) var projectOrder: [String]
    public internal(set) var peek: RailPeek?
    public internal(set) var peekY: CGFloat = 0
    public var rename = AliasEdit()
    public var external: Set<String> = []
    @ObservationIgnored public var dragSource: SessionRef?
    @ObservationIgnored private var titles: [SessionRef: TerminalSession] = [:]
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored var filterTask: Task<Void, Never>?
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
        projectOrder = defaults.stringArray(forKey: RailProjectOrder.key) ?? []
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
        reflatten()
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
        reflatten()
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

    func setWidth(_ w: CGFloat) {
        rawWidth = w
        apply(RailWidth.settle(w))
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
