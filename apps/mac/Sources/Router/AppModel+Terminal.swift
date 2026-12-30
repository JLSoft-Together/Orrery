import AppKit
import Foundation
import Observation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureTerminal

public enum TerminalWiring {
    public enum FileRoute: Equatable, Sendable {
        case files(root: String)
        case reveal
        case none
    }

    public static func parkedTabIds(rows: [CoreRailItem], tabs: [PaneTab], paneKey: (PaneTab) -> String) -> Set<String> {
        let keys = Set(rows.filter { $0.isRow && $0.state == "parked" }.compactMap(\.paneKey))
        guard !keys.isEmpty else { return [] }
        return Set(tabs.filter { keys.contains(paneKey($0)) }.map(\.id))
    }

    public static func deferredTabIds(groups: [PaneGroup]) -> Set<String> {
        var out: Set<String> = []
        for g in groups {
            let active = g.active?.id
            for t in g.tabs where t.id != active && isTerminal(t) { out.insert(t.id) }
        }
        return out
    }

    static func isTerminal(_ tab: PaneTab) -> Bool {
        switch tab.source {
        case .shell: return tab.mode == .terminal
        case .session(let ref): return tab.mode == .terminal && ref.isLocal
        default: return false
        }
    }

    public static func fileRoute(path: String, root: String?, exists: Bool) -> FileRoute {
        guard exists else { return .none }
        guard let root, !root.isEmpty else { return .reveal }
        let base = root.hasSuffix("/") ? root : root + "/"
        return path.hasPrefix(base) ? .files(root: root) : .reveal
    }
}

extension AppModel {
    func wireAppHooks() {
        wireTerminalHooks()
        terminals.onOpenFile = { [weak self] path, line, column in self?.openTerminalFile(path, line: line, column: column) }
        terminals.onWake = { [weak self] tabId in self?.wakePane(tabId) }
        terminals.onNotice = { [weak self] _, notice in
            self?.showToast(ToastItem(notice.isBookmark ? .bookmark : .copy, title: L.s(notice.key), seconds: 2))
        }
        terminals.onAgentPaste = { [weak self] tabId in self?.readyAgentTools().attach.keepPasted(pane: tabId) }
        terminals.hasAgent = { [weak self] pid in self?.hasAgent(under: pid) ?? false }
        observeParked()
        observeTips()
        wireHistoryResume()
        wireCmdHistory()
        wireTermProblems()
        wireAdopt()
    }

    func wakePane(_ tabId: String) {
        pushCoreContexts()
        guard let wake = paneWake, let tab = workspace.layout.allTabs.first(where: { $0.id == tabId }) else { return }
        let key = corePaneFacts.paneKey(tab)
        Task { await wake.wake(paneKeys: [key]) }
    }

    func observeParked() {
        syncParked()
        withObservationTracking {
            _ = core.railRows
            _ = marksRevision
            _ = workspace.layout.groups
        } onChange: { [weak self] in
            Task { @MainActor [weak self] in self?.observeParked() }
        }
    }

    func syncParked() {
        let tabs = workspace.layout.allTabs
        let facts = corePaneFacts
        let parked = TerminalWiring.parkedTabIds(rows: core.railRows, tabs: tabs, paneKey: facts.paneKey)
        terminals.syncParked(parked, tabs: tabs.map(\.id))
    }

    func openTerminalFile(_ path: String, line: Int?, column: Int?) {
        let full = (path as NSString).standardizingPath
        let exists = FileManager.default.fileExists(atPath: full)
        switch TerminalWiring.fileRoute(path: full, root: toolCwd, exists: exists) {
        case .files(let root): openPaletteFile(full, root: root)
        case .reveal: NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: full)])
        case .none: break
        }
    }

    func jumpToNextAnswerable() {
        guard let card = inbox.nextAnswerable(after: inbox.selectedId) else { return }
        inbox.select(card.id)
        if card.canOpenPane { openSession(card.session) }
    }
}
