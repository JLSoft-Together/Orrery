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
import FeatureDisk
import FeatureRun
import FeatureAgentTools

public enum AppPage: Sendable, Equatable {
    case workspace, inbox, orbit, usage, run, devices, disk, history, settings
}

public enum AppOverlay {
    case commands, jump
    case newSession(NewSessionModel)
    case confirm(ConfirmRequest)
    case note(SessionRef)
    case projects, layouts, overview
    case restore(RestorePickerModel)
    case planBoard, prompts, queue(String), cmdHistory(String), agentTools, devTools(DevToolsModel)
    case secretGuard
    case deviceTool(DeviceToolSession)
    case textCompare(TextCompareModel), handoffCompact(CompactModel), agentChoice(AgentChoiceModel)
    case turnReview(CheckpointModel, name: String, cwd: String)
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
    @ObservationIgnored public var settingsReturn: AppPage = .workspace
    @ObservationIgnored public internal(set) var paneInput: any PaneInput = LoggingPaneInput()
    @ObservationIgnored public var chatReply: ChatReply?
    @ObservationIgnored let toolModels = ToolModelCache()
    @ObservationIgnored let launchTemplates: LaunchTemplateStore
    @ObservationIgnored let workspaceMirror = WorkspaceMirrorWriter()
    @ObservationIgnored public let paneRequests = PaneRequestDesk()
    @ObservationIgnored let localeSync = LocaleSync()
    @ObservationIgnored public let alerts = AlertDesk()
    @ObservationIgnored let defaults: UserDefaults
    public var page: AppPage = .workspace
    public var orbitEnabled = CommandId.orbitEnabled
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
    public let channels: ChannelHub
    public let disk: DiskModel
    public let run: RunModel
    public let devices: DevicesModel
    public let history = HistoryModel()
    public let prompts: PromptStore
    public let queues: PromptQueueStore
    public var planBoard: PlanBoardModel?
    public var agentTools: AgentToolsModel?
    public var secretHits: [SecretHit] = []
    public var clashRevision = 0
    public internal(set) var core = CoreDerived()
    public var marksRevision = 0
    public let mcpWatch = McpWatch()
    public let planFeed = PlanFeed()
    @ObservationIgnored var coreTask: Task<Void, Never>?
    @ObservationIgnored var lastContexts = CoreContextCache()
    @ObservationIgnored public var paneWake: FfiPaneWake?
    @ObservationIgnored var seenClashes: Set<String> = []
    @ObservationIgnored var clashPrimed = false
    @ObservationIgnored var secretProceed: (() -> Void)?
    @ObservationIgnored var secretCancel: (() -> Void)?
    @ObservationIgnored var secretRepo: String?
    @ObservationIgnored var queueStatus: [String: SessionStatus] = [:]
    public let projectMRU: ProjectMRU
    public let projectForget: ProjectForget
    public var toast: ToastItem?
    public let toasts = ToastCenter()
    public var paletteStep = 0
    public var paletteCommit = 0
    public let restore: RestoreStore
    @ObservationIgnored var projectsByKey = false
    @ObservationIgnored var started = false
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
        self.defaults = Prefs.registered(defaults)
        self.git = git
        self.files = files
        let settings = SettingsModel(theme: theme, defaults: defaults)
        self.settings = settings
        self.terminals = TerminalRegistry(fontSize: settings.terminalFontSize)
        self.worktrees = WorktreeIndex(git: git)
        self.rail = RailModel(defaults: defaults)
        self.workspace = WorkspaceModel(defaults: defaults)
        self.orbit = OrbitModel(defaults: defaults)
        self.usage = UsageModel(defaults: defaults)
        self.pins = SessionPins(defaults: defaults)
        self.layouts = LayoutStore(defaults: defaults)
        self.restore = RestoreStore(defaults: defaults)
        self.projectMRU = ProjectMRU(defaults: defaults)
        self.projectForget = ProjectForget(defaults: defaults)
        let channels = ChannelHub()
        self.channels = channels
        self.disk = DiskModel(hub: channels)
        self.run = RunModel(hub: channels)
        self.run.mask = { NotificationText.mask($0) }
        self.devices = DevicesModel(hub: channels)
        settings.hub = channels
        self.prompts = PromptStore(defaults: defaults, hub: channels)
        self.queues = PromptQueueStore(defaults: defaults)
        self.launchTemplates = LaunchTemplateStore(defaults: defaults)
        self.machineName = L.s("machine.local")
        settings.onFontSize = { [weak self] size in self?.terminals.fontSize = CGFloat(size) }
        settings.onLanguage = { [weak self] in self?.languageRevision += 1; self?.pushLocale(); self?.syncPresence() }
        history.open = { [weak self] id in self?.openSession(id) }
        wireDevicesPanel()
        paneInput = WorkspacePaneInput(paste: tabPaste(), fallback: LoggingPaneInput())
    }

    public var paletteOpen: Bool {
        if case .commands = overlay { return true }
        return false
    }

    public func start() {
        monitor.start()
        wireAppHooks()
        startCore()
        refresh()
        clock.onTick { [weak self] now in self?.clockTick(now) }
        clock.start()
        scheduleStartLayout()
    }

    func clockTick(_ now: Date) {
        guard now.timeIntervalSince(lastSlowTick) >= 30 else { return }
        lastSlowTick = now
        refresh()
    }

    public func stop() {
        restore.finish(workspace.layout)
        clock.stop()
        stopCore()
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
        refreshTools(machines)
        observeClashes()
        observeAway(machines)
        notifier?.observe(notifyInputs(machines))
        observeAlerts()
        refreshInbox()
        pushCoreContexts()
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
        touchFocusedProject()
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

    public func closeFocusedTab() {
        if let id = workspace.focusedTab?.id { requestClose([id]) }
    }

    public func toggleMode() {
        workspace.layout.toggleMode()
    }

    public func showInbox() {
        page = page == .inbox ? .workspace : .inbox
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
        case .settings: toggleSettings()
        case .nextTheme: theme.cycle()
        case .compact: toggleCompact()
        case .commandPanel: toggleCommandPanel()
        case .reopenClosed: reopenClosed()
        case .overview: showOverview()
        case .focusMode: toggleFocusMode()
        case .projects: openProjects()
        case .layouts: showLayouts()
        case .gitLog, .run, .devices, .disk, .history, .planBoard, .agentTools, .devTools, .prompts, .queue, .zoomIn, .zoomOut, .zoomReset, .toggleRail, .filterRail, .shareMode, .answerNext, .sideRight, .paneZoom, .dimInactive, .focusLeft, .focusRight, .focusUp, .focusDown, .swapLeft, .swapRight, .swapUp, .swapDown: performTool(command)
        }
    }

    private func toggle(_ kind: AppOverlay) {
        switch (overlay, kind) {
        case (.commands, .commands), (.jump, .jump): overlay = nil
        case (.projects, .projects): stepProjects()
        default: overlay = kind
        }
    }
}
