import Foundation
import CoreGraphics
import Observation
import OrreryBridge
import OrreryUI
import FeatureRail
import FeatureWorkspace
import FeatureTerminal
import FeatureInbox
import FeatureLaunch
import FeatureGit
import FeatureFiles
import FeatureSettings
import FeatureNotify
import FeatureOrbit
import FeatureUsage

public enum AppPage: Sendable, Equatable {
    case workspace, inbox, orbit, usage
}

public enum AppOverlay {
    case commands, jump
    case newSession(NewSessionModel)
    case confirm(ConfirmRequest)
    case note(SessionRef)
    case projects, layouts, overview
}

public struct TitleChrome: Sendable, Equatable {
    public var height: CGFloat
    public var leading: CGFloat

    public init(height: CGFloat, leading: CGFloat) {
        self.height = height
        self.leading = leading
    }
}

@MainActor
@Observable
public final class AppModel {
    public let monitor: MonitorStore
    public let theme: ThemeStore
    public let hub: MachineHub
    public let rail: RailModel
    public let workspace: WorkspaceModel
    public let inbox = InboxModel()
    public let settings: SettingsModel
    public let worktrees: WorktreeIndex
    public let orbit: OrbitModel
    public let usage: UsageModel
    public let pins: SessionPins
    public var languageRevision = 0
    @ObservationIgnored public var processes: any ProcessControl = SignalProcessControl()
    @ObservationIgnored public let terminals: TerminalRegistry
    @ObservationIgnored public let git: any GitSource
    @ObservationIgnored public let files: any FileSource
    @ObservationIgnored public var notifier: Notifier?
    @ObservationIgnored public var openSettingsWindow: (() -> Void)?
    @ObservationIgnored public internal(set) var paneInput: any PaneInput = LoggingPaneInput()
    @ObservationIgnored var changesModels: [String: ChangesModel] = [:]
    @ObservationIgnored var filesModels: [String: FilesModel] = [:]
    @ObservationIgnored let defaults: UserDefaults
    public var page: AppPage = .workspace
    public var overlay: AppOverlay?
    public var chrome = TitleChrome(height: Size.titleBar, leading: Size.trafficLights)
    public let machineName: String
    public let clock = AgeClock()
    public var compact = false
    public var awaySummary: AwaySummary?
    public var noteDraft = ""
    public var dismissedConflicts: Set<String> = []
    public var overview: PaneOverview?
    public let layouts: LayoutStore
    @ObservationIgnored var overviewByKey = false
    @ObservationIgnored var away = AwayTracker()
    @ObservationIgnored var lastSlowTick = Date.distantPast

    public init(
        monitor: MonitorStore, theme: ThemeStore, hub: MachineHub = MachineHub(), defaults: UserDefaults = .standard,
        git: any GitSource = UnavailableGitSource(), files: any FileSource = LocalFileSource()
    ) {
        self.monitor = monitor
        self.theme = theme
        self.hub = hub
        self.defaults = defaults
        self.git = git
        self.files = files
        let settings = SettingsModel(theme: theme, defaults: defaults)
        self.settings = settings
        self.terminals = TerminalRegistry(fontSize: settings.terminalFontSize)
        self.worktrees = WorktreeIndex(git: git)
        self.rail = RailModel(defaults: defaults)
        self.workspace = WorkspaceModel()
        self.orbit = OrbitModel(defaults: defaults)
        self.usage = UsageModel(defaults: defaults)
        self.pins = SessionPins(defaults: defaults)
        self.layouts = LayoutStore(defaults: defaults)
        self.machineName = L.s("machine.local")
        settings.onFontSize = { [weak self] size in self?.terminals.fontSize = CGFloat(size) }
        settings.onLanguage = { [weak self] in self?.languageRevision += 1 }
        let terms = terminals
        paneInput = WorkspacePaneInput(paste: { text, id in terms.paste(text, tabId: id) }, fallback: LoggingPaneInput())
    }

    public var paletteOpen: Bool {
        if case .commands = overlay { return true }
        return false
    }

    public func start() {
        monitor.start()
        refresh()
        clock.onTick { [weak self] now in self?.clockTick(now) }
        clock.start()
    }

    func clockTick(_ now: Date) {
        guard now.timeIntervalSince(lastSlowTick) >= 30 else { return }
        lastSlowTick = now
        refresh()
    }

    public func stop() {
        clock.stop()
        monitor.stop()
        terminals.closeAll()
    }

    public func refresh() {
        let machines = machineStates
        worktrees.ensure(monitor.state.orderedTerminals.compactMap(\.cwd))
        rail.update(
            machines.map { RailMachineInput(info: $0.info, state: $0.state) }, noBranch: L.s("rail.noBranch"), worktrees: worktrees.table,
            pins: pins.keys, favorites: Set(monitor.state.favorites.map(\.dir)), pinOrder: pins.order
        )
        refreshMonitorPages(machines)
        observeAway(machines)
        notifier?.observe(notifyInputs(machines))
        inbox.update(machines.map { InboxMachineInput(info: $0.info, state: $0.state, questions: hub.questions(machine: $0.info.id)) })
        for m in machines {
            for t in m.state.orderedTerminals {
                workspace.layout.retitle(session: SessionRef(machine: m.info.id, id: t.id), title: t.displayName)
            }
        }
    }

    public func openSession(_ ref: SessionRef) {
        let t = session(ref)
        page = .workspace
        workspace.layout.openSession(ref, title: t?.displayName ?? ref.id, cwd: ref.isLocal ? t?.cwd : nil)
    }

    public func openSession(_ id: String) {
        openSession(SessionRef(id: id))
    }

    public func newShell() {
        page = .workspace
        workspace.layout.openShell(title: L.s("ws.shellTitle"), cwd: focusedLocalCwd)
    }

    public func splitRight() {
        page = .workspace
        workspace.layout.splitRight(title: L.s("ws.shellTitle"), cwd: focusedLocalCwd)
    }

    public func closeTab(_ id: String) {
        workspace.layout.close(id)
        terminals.close(id)
        changesModels[id] = nil
        filesModels[id] = nil
    }

    public func closeFocusedTab() {
        if let id = workspace.focusedTab?.id { closeTab(id) }
    }

    public func toggleMode() {
        workspace.layout.toggleMode()
    }

    public func showInbox() {
        page = page == .inbox ? .workspace : .inbox
    }

    public func showNewSession() {
        overlay = .newSession(NewSessionModel(machines: launchMachines(), preferredProject: focusedLocalCwd, defaults: defaults, git: git))
    }

    public func launch(_ request: LaunchRequest) {
        overlay = nil
        guard request.machine == MachineInfo.localId else { return }
        page = .workspace
        workspace.layout.openShell(title: L.s("launch.agent.\(request.agent.rawValue)"), cwd: request.cwd, command: request.command)
        worktrees.refreshAll()
    }

    public func answer(cardId: String, choice: AnswerChoice) {
        guard let card = inbox.card(cardId) else { return }
        let sink = hub.sink(for: card.session.machine)
        Task { await inbox.answer(cardId: cardId, choice: choice, sink: sink) }
    }

    var focusedLocalCwd: String? {
        guard let tab = workspace.focusedTab, tab.session?.isLocal ?? true else { return nil }
        return tab.cwd
    }

    public var windowTitle: String {
        if page == .inbox { return "Orrery: " + L.s("inbox.title") }
        if page == .orbit { return "Orrery: " + L.s("orbit.title") }
        if page == .usage { return "Orrery: " + L.s("usage.title") }
        guard let tab = workspace.focusedTab else { return "Orrery" }
        let h = header(for: tab)
        let parts = [h.project, h.branch].compactMap { $0 }
        return parts.isEmpty ? "Orrery" : "Orrery: " + parts.joined(separator: " / ")
    }

    public func perform(_ command: CommandId) {
        switch command {
        case .palette: toggle(.commands)
        case .jump: toggle(.jump)
        case .newSession: showNewSession()
        case .newShell: newShell()
        case .splitRight: splitRight()
        case .closeTab: closeFocusedTab()
        case .toggleChat: toggleMode()
        case .needsYou: showInbox()
        case .orbit: show(.orbit)
        case .usage: show(.usage)
        case .files: openTool(.files, cwd: toolCwd)
        case .changes: openTool(.changes, cwd: toolCwd)
        case .settings: openSettingsWindow?()
        case .nextTheme: theme.cycle()
        case .compact: toggleCompact()
        case .commandPanel: toggleCommandPanel()
        case .reopenClosed: reopenClosed()
        case .overview: showOverview()
        case .focusMode: toggleFocusMode()
        case .projects: toggle(.projects)
        case .layouts: showLayouts()
        }
    }

    private func toggle(_ kind: AppOverlay) {
        switch (overlay, kind) {
        case (.commands, .commands), (.jump, .jump), (.projects, .projects): overlay = nil
        default: overlay = kind
        }
    }
}
