import Foundation
import Observation
import OrreryBridge
import OrreryUI
import FeatureRail
import FeatureWorkspace
import FeatureTerminal

@MainActor
@Observable
public final class AppModel {
    public let monitor: MonitorStore
    public let theme: ThemeStore
    public let rail: RailModel
    public let workspace: WorkspaceModel
    @ObservationIgnored public let terminals = TerminalRegistry()
    public var paletteOpen = false
    public var terminalCount = 0
    public let machineName: String
    @ObservationIgnored private var ticker: Task<Void, Never>?

    public init(monitor: MonitorStore, theme: ThemeStore, defaults: UserDefaults = .standard) {
        self.monitor = monitor
        self.theme = theme
        self.rail = RailModel(defaults: defaults)
        self.workspace = WorkspaceModel()
        self.machineName = L.s("machine.local")
    }

    public func start() {
        monitor.start()
        refreshRail()
        ticker = Task { [weak self] in
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(30))
                self?.refreshRail()
            }
        }
    }

    public func stop() {
        ticker?.cancel()
        monitor.stop()
        terminals.closeAll()
    }

    public func refreshRail() {
        rail.update(monitor.state, machine: machineName, online: !monitor.isStale, noBranch: L.s("rail.noBranch"))
        for t in monitor.state.orderedTerminals { workspace.layout.retitle(sessionId: t.id, title: t.displayName) }
    }

    public func openSession(_ id: String) {
        let t = monitor.state.terminals[id]
        workspace.layout.openSession(id, title: t?.displayName ?? id, cwd: t?.cwd)
    }

    public func newShell() {
        workspace.layout.openShell(title: L.s("ws.shellTitle"), cwd: workspace.focusedTab?.cwd)
        terminalCount = workspace.layout.allTabs.count
    }

    public func splitRight() {
        workspace.layout.splitRight(title: L.s("ws.shellTitle"), cwd: workspace.focusedTab?.cwd)
        terminalCount = workspace.layout.allTabs.count
    }

    public func closeTab(_ id: String) {
        workspace.layout.close(id)
        terminals.close(id)
        terminalCount = workspace.layout.allTabs.count
    }

    public func closeFocusedTab() {
        if let id = workspace.focusedTab?.id { closeTab(id) }
    }

    public func toggleMode() {
        workspace.layout.toggleMode()
    }

    public func openFirstWaiting() {
        if let t = monitor.state.orderedTerminals.first(where: { $0.status == .waiting }) { openSession(t.id) }
    }

    public func header(for tab: PaneTab) -> PaneHeaderInfo {
        guard let sid = tab.sessionId, let t = monitor.state.terminals[sid] else {
            return PaneHeaderInfo(machine: machineName, project: Format.lastPathComponent(tab.cwd), branch: nil, status: nil)
        }
        return PaneHeaderInfo(machine: machineName, project: Format.lastPathComponent(t.cwd), branch: t.gitBranch, status: t.status)
    }

    public func status(for tab: PaneTab) -> SessionStatus? {
        tab.sessionId.flatMap { monitor.state.terminals[$0]?.status }
    }

    public var windowTitle: String {
        guard let tab = workspace.focusedTab else { return "Orrery" }
        let h = header(for: tab)
        let parts = [h.project, h.branch].compactMap { $0 }
        return parts.isEmpty ? "Orrery" : "Orrery: " + parts.joined(separator: " / ")
    }

    public func perform(_ command: CommandId) {
        switch command {
        case .palette: paletteOpen.toggle()
        case .newShell: newShell()
        case .splitRight: splitRight()
        case .closeTab: closeFocusedTab()
        case .toggleChat: toggleMode()
        case .needsYou: openFirstWaiting()
        case .nextTheme: theme.cycle()
        }
    }

    public func paletteItems() -> [PaletteItem] {
        var items: [PaletteItem] = CommandId.allCases.filter { $0 != .palette }.map { cmd in
            PaletteItem(id: cmd.rawValue, title: L.s(cmd.titleKey), icon: cmd.icon, shortcut: cmd.shortcut) { [weak self] in self?.perform(cmd) }
        }
        for id in ThemeId.allCases {
            items.append(PaletteItem(id: "theme.\(id.rawValue)", title: L.s("cmd.theme"), subtitle: L.s(id.labelKey), icon: .theme) { [weak self] in self?.theme.id = id })
        }
        for t in monitor.state.orderedTerminals {
            items.append(PaletteItem(id: "s.\(t.id)", title: t.displayName, subtitle: Format.lastPathComponent(t.cwd), icon: .jump) { [weak self] in self?.openSession(t.id) })
        }
        return items
    }
}
