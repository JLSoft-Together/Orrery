import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class WorkspaceModel {
    public var layout = WorkspaceLayout() { didSet { track() } }
    public private(set) var mru: [String] = []
    public private(set) var focusTabs: Set<String> = []
    public internal(set) var stageMode: StageMode
    public internal(set) var stageCount: Int
    public internal(set) var stagePair = WsPair(left: nil, right: nil)
    public internal(set) var undo: LayoutUndoState?
    public var renamingTabId: String?
    public internal(set) var zoomedGroupId: String?
    public internal(set) var splitHintSkipped: [String]
    public var dimInactive: Bool { didSet { defaults.set(dimInactive ? "1" : "0", forKey: Self.dimKey) } }
    public let rightSide: RightSideModel
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored var undoTask: Task<Void, Never>?
    @ObservationIgnored public var onDropRejected: (() -> Void)?
    @ObservationIgnored public var sessionMeta: ((SessionRef) -> (title: String, cwd: String?)?)?

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        rightSide = RightSideModel(defaults: defaults)
        dimInactive = defaults.string(forKey: Self.dimKey) == "1"
        splitHintSkipped = SplitHint.parseSkipped(defaults.string(forKey: SplitHint.skipKey))
        let raw = defaults.string(forKey: StageMode.modeKey)
        stageMode = raw == nil ? .grid : StageMode(WsStage.mode(raw))
        stageCount = WsStage.count(defaults.string(forKey: StageMode.countKey))
    }

    public var isFocusMode: Bool {
        guard let id = layout.focusedTab?.id else { return false }
        return focusTabs.contains(id)
    }

    public func toggleFocus() {
        guard let id = layout.focusedTab?.id else { return }
        if focusTabs.contains(id) { focusTabs.remove(id) } else { focusTabs.insert(id) }
    }

    public func activate(_ tabId: String) {
        layout.activate(tabId)
    }

    private func track() {
        let live = Set(layout.allTabs.map(\.id))
        var next = mru.filter { live.contains($0) }
        if let id = layout.focusedTab?.id, next.first != id {
            next.removeAll { $0 == id }
            next.insert(id, at: 0)
        }
        if next != mru { mru = next }
        if !focusTabs.isSubset(of: live) { focusTabs.formIntersection(live) }
        let active = layout.focusedGroup?.id
        let pair = WsStage.follow(stagePair, active: active)
        if pair != stagePair { stagePair = pair }
        normalizeZoom()
    }

    public var focusedTab: PaneTab? { layout.focusedTab }
    public var focusedSession: SessionRef? { layout.focusedTab?.session }
}

extension PaneTab {
    public var icon: Icon {
        switch source {
        case .session, .shell: .terminal
        case .changes: .diff
        case .files: .folder
        case .log: .branch
        }
    }
}

public struct PaneHeaderInfo: Equatable {
    public var machine: String
    public var project: String?
    public var branch: String?
    public var status: SessionStatus?
    public var changes: Int?
    public var clash: [ClashFile] = []
    public var limitResetsAt: String?
    public var mcpMissing = false
    public var external = false

    public init(machine: String, project: String?, branch: String?, status: SessionStatus?, changes: Int? = nil) {
        self.machine = machine
        self.project = project
        self.branch = branch
        self.status = status
        self.changes = changes
    }
}

public struct WorkspaceHooks {
    public var header: (PaneTab) -> PaneHeaderInfo
    public var tabStatus: (PaneTab) -> SessionStatus?
    public var newShell: () -> Void
    public var splitRight: () -> Void
    public var closeTab: (String) -> Void
    public var openTool: (PaneSource, PaneTab) -> Void
    public var toggleFocus: () -> Void
    public var reopenClosed: () -> Void
    public var showLayouts: () -> Void
    public var showOverview: () -> Void
    public var clashMenu: (PaneTab, [ClashFile]) -> [MenuEntry] = { _, _ in [] }
    public var queue: (PaneTab) -> Void = { _ in }
    public var queueCount: (PaneTab) -> Int = { _ in 0 }
    public var closeTabs: (([String]) -> Void)?
    public var reloadMcp: (PaneTab) -> Void = { _ in }
    public var ownsPane: (PaneTab) -> Bool = { _ in true }
    public var compact: (PaneTab) -> (() -> Void)? = { _ in nil }
    public var adopt: (PaneTab) -> Void = { _ in }

    public init(
        header: @escaping (PaneTab) -> PaneHeaderInfo, tabStatus: @escaping (PaneTab) -> SessionStatus?,
        newShell: @escaping () -> Void, splitRight: @escaping () -> Void, closeTab: @escaping (String) -> Void,
        openTool: @escaping (PaneSource, PaneTab) -> Void = { _, _ in },
        toggleFocus: @escaping () -> Void = {}, reopenClosed: @escaping () -> Void = {},
        showLayouts: @escaping () -> Void = {}, showOverview: @escaping () -> Void = {}
    ) {
        self.toggleFocus = toggleFocus
        self.reopenClosed = reopenClosed
        self.showLayouts = showLayouts
        self.showOverview = showOverview
        self.openTool = openTool
        self.header = header
        self.tabStatus = tabStatus
        self.newShell = newShell
        self.splitRight = splitRight
        self.closeTab = closeTab
    }
}
