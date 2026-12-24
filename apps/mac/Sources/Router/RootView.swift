import SwiftUI
import OrreryBridge
import OrreryUI
import FeatureRail
import FeatureWorkspace
import FeatureAgentTools
import FeatureTerminal
import FeatureInbox
import FeatureLaunch
import FeatureGit
import FeatureFiles
import FeatureOrbit
import FeatureUsage
import FeaturePalette
import FeatureSettings
import FeatureRun

public struct RootView: View {
    @Bindable var app: AppModel
    let onTitle: (String) -> Void

    public init(app: AppModel, onTitle: @escaping (String) -> Void) {
        self.app = app
        self.onTitle = onTitle
    }

    public var body: some View {
        VStack(spacing: 0) {
            TitleBarView(title: app.windowTitle, chrome: app.chrome, commands: { app.perform(.palette) }, jump: { app.perform(.jump) }) { InboxChip(app: app, anchor: .titleBar) }
            if app.compact {
                CompactView(model: app.orbit, actions: app.compactActions) { app.toggleCompact() }
                    .background { SkyBackdrop() }
                    .kitSurface(.canvas)
            } else {
                shell
            }
        }
        .id(app.languageRevision)
        .kitSurface(.chrome)
        .overlay { overlay }
        .overlay { SettingsDialogLayer(model: app.settings) }
        .overlay(alignment: .bottomTrailing) { toastLayer }
        .overlay(alignment: .bottom) { ShareBar(app: app) }
        .overlay(alignment: .top) { ZoomHud(percent: app.theme.zoomPercent).padding(.top, Size.titleBar + Space.md) }
        .ignoresSafeArea()
        .themed(app.theme)
        .environment(app.clock)
        .preferredColorScheme(app.theme.palette.isDark ? .dark : .light)
        .onChange(of: app.monitor.state, initial: true) {
            app.refresh()
            Task { await app.followShellLimits() }
        }
        .onChange(of: app.monitor.isStale) { app.refresh() }
        .onChange(of: app.monitor.isStale, initial: true) {
            app.syncNotifyPrefs()
            app.syncPresence()
        }
        .environment(\.codeMinimap, app.settings.prefs.flag("minimap"))
        .onChange(of: app.settings.prefs.count("maxPanes"), initial: true) { _, n in app.workspace.layout.maxGroups = n }
        .onChange(of: app.monitor.state.notify, initial: true) { app.mirrorNotifyPrefs() }
        .onChange(of: app.worktrees.table) { app.refresh() }
        .onChange(of: app.workspace.layout) { app.pushCoreContexts() }
        .onChange(of: app.usage.query) { app.pushCoreContexts() }
        .onChange(of: app.core.inbox) { app.refreshInbox() }
        .onChange(of: app.problemRoots, initial: true) { app.terminals.problemScan.rootsChanged() }
        .onChange(of: app.windowTitle, initial: true) { onTitle(app.windowTitle) }
        .onChange(of: app.theme.id) { app.terminals.retheme(app.theme.terminalPalette) }
        .onChange(of: app.theme.terminalClear) { app.terminals.retheme(app.theme.terminalPalette) }
        .sheet(isPresented: Bindable(app.editorDesk.drafts).listOpen) {
            DraftListDialog(center: app.editorDesk.drafts) { app.openPaletteFile($0.path, root: $0.root) }
                .themed(app.theme)
                .environment(app.clock)
        }
        .task {
            app.start()
            await app.editorDesk.drafts.checkStartup()
        }
    }

    @ViewBuilder private var shell: some View {
        HStack(spacing: 0) {
            if !app.focusMode { AppRailView(selected: app.appRailSelected, waiting: app.rail.tree.waitingCount, orbitEnabled: app.orbitEnabled) { app.selectAppRail($0) } }
            if app.settingsOpen {
                SettingsNav(model: app.settings) { app.closeSettings() }
                    .zIndex(1)
            } else if !app.focusMode {
                RailView(
                    model: app.rail,
                    selectedSession: app.workspace.focusedSession,
                    inboxSelected: app.page == .inbox,
                    orbitSelected: app.page == .orbit,
                    loading: app.monitor.connection == .connecting && app.monitor.state.terminals.isEmpty,
                    actions: RailActions(
                        openSession: { app.openSession($0) },
                        search: { app.perform(.jump) },
                        inbox: { app.perform(.needsYou, via: .mouse) },
                        orbit: { app.perform(.orbit) },
                        settings: { app.perform(.settings) },
                        help: { app.showHelp() },
                        sessionMenu: { app.sessionMenu($0) },
                        projectMenu: { app.railProjectMenu($0) },
                        rename: { app.rename($0, alias: $1) },
                        bulkMenu: { app.bulkMenu($0) },
                        movePin: { app.movePin($0, to: $1) },
                        mergeSession: { app.mergeSession($0, into: $1) },
                        dropRejected: { app.rejectDrop() },
                        adopt: { app.startAdopt($0) },
                        addProject: { app.addProject() },
                        machineMenu: { app.railMachineMenu($0) },
                        worktreeMenu: { app.railWorktreeMenu($0) }
                    ),
                    mask: { app.shell.share.shown($0) },
                    showsPages: false,
                    orbitEnabled: app.orbitEnabled
                )
                .zIndex(1)
            }
            VStack(spacing: Space.md) {
                SignalBanners(app: app)
                DraftNotice(center: app.editorDesk.drafts)
                main.frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            .padding(Space.md)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .shellCard(railShown: app.settingsOpen || !app.focusMode, statusShown: !app.focusMode, sideShown: app.sideRightWidth != nil)
            .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { app.rightSide.room = $0 + (app.sideRightWidth ?? 0) }
            if let w = app.sideRightWidth { SideRightSlot(app: app, width: w) }
        }
        if !app.focusMode { StatusBarView(app: app) }
    }

    @ViewBuilder private var main: some View {
        switch app.page {
        case .workspace:
            WorkspaceView(model: app.workspace, hooks: hooks) { tab, focused in
                PaneContent(app: app, tab: tab, focused: focused)
            }
        case .inbox:
            InboxView(model: app.inbox, actions: app.inboxActions)
        case .orbit:
            OrbitView(model: app.orbit, actions: app.orbitActions, loading: app.monitor.connection == .connecting && app.monitor.state.terminals.isEmpty, stale: app.monitor.isStale)
        case .usage:
            UsageView(model: app.usage, connection: app.monitor.connection, retry: { app.retryUsage() })
        case .run, .devices, .disk, .history:
            ToolPages(app: app)
        case .settings:
            SettingsContent(model: app.settings)
        }
    }

    @ViewBuilder private var overlay: some View {
        switch app.overlay {
        case .commands:
            PaletteView(model: app.paletteModel())
        case .jump:
            PaletteView(model: app.jumpModel(), placeholder: L.s("jump.placeholder"))
        case .confirm(let request):
            ConfirmCard(
                request.icon, title: request.title, message: request.message, confirmTitle: request.confirmTitle,
                destructive: request.destructive, confirm: request.run, cancel: { app.overlay = nil }
            )
        case .newSession(let model):
            NewSessionSheet(model: model, create: { app.launch($0) }, quick: { app.launchQuick($0) }, dismiss: { app.overlay = nil })
        case .note(let ref):
            SessionNoteDialog(
                title: app.session(ref)?.displayName ?? ref.id, text: $app.noteDraft, hasNote: app.session(ref)?.note != nil,
                save: { app.saveNote() }, delete: { app.deleteNote() }, cancel: { app.overlay = nil }
            )
        case .projects:
            CommandPalette(placeholder: L.s("projects.placeholder"), items: app.projectItems(), step: app.paletteStep, commit: app.paletteCommit, hints: app.projectHints) { app.overlay = nil }
        case .layouts:
            LayoutsDialog(store: app.layouts, canSave: !app.workspace.layout.isEmpty, actions: app.layoutsActions)
        case .restore(let model):
            RestorePickerDialog(model: model, actions: app.restorePickerActions)
        case .overview:
            if app.overview != nil {
                PaneOverviewView(
                    overview: Binding(get: { app.overview ?? PaneOverview(items: []) }, set: { app.overview = $0 }),
                    commit: { app.commitOverview($0) }, dismiss: { app.dismissOverview() }
                )
            }
        case .devTools(let model):
            DevToolsDialog(model: model) { app.overlay = nil }
        case .planBoard, .prompts, .queue, .secretGuard, .cmdHistory, .agentTools:
            ToolOverlays(app: app)
        case .turnReview(let model, let name, let cwd):
            TurnReviewDialog(model: model, name: name, openChanges: { app.closeTurnReview(); app.openTool(.changes, cwd: cwd) }, dismiss: { app.closeTurnReview() })
        case .agentChoice(let model):
            AgentChoiceDialog(model: model) { app.overlay = nil }
        case .handoffCompact(let model):
            CompactDialog(model: model)
        case .textCompare(let model):
            TextCompareDialog(model: model) { app.overlay = nil }
        case .deviceTool(let session):
            DeviceToolDialog(session: session, dismiss: { app.overlay = nil })
        case nil:
            EmptyView()
        }
    }

    @ViewBuilder private var toastLayer: some View {
        VStack(alignment: .trailing, spacing: Space.md) {
            ForEach(app.toasts.rows) { t in
                CoreToastCard(
                    toast: t,
                    hold: { app.holdCoreToast(t.id, $0) },
                    act: { app.actCoreToast(t.id, $0) },
                    close: { app.closeCoreToast(t.id) }
                )
            }
            if let t = app.toast {
                ToastView(item: t) { app.dismissToast() }
                    .id(t.id)
            }
        }
        .padding(.trailing, Space.x3)
        .padding(.bottom, Size.statusBar + Space.lg)
    }

    private var hooks: WorkspaceHooks {
        WorkspaceHooks(
            header: { app.header(for: $0) },
            tabStatus: { app.status(for: $0) },
            newShell: { app.perform(.newShell, via: .mouse) },
            splitRight: { app.perform(.splitRight, via: .mouse) },
            closeTab: { app.closeTab($0, via: .mouse) },
            openTool: { app.openTool($0, for: $1) },
            toggleFocus: { app.perform(.focusMode) },
            reopenClosed: { app.perform(.reopenClosed) },
            showLayouts: { app.perform(.layouts) },
            showOverview: { app.perform(.overview) }
        ).with(clashMenu: { app.clashMenu($0, $1) }, queue: { app.overlay = .queue($0.id) }, queueCount: { app.queues.queue($0.id).items.count })
            .with(closeTabs: { app.requestClose($0) })
            .with(reloadMcp: { app.reloadMcp($0) }, ownsPane: { app.terminals.isSpawned($0.id) })
            .with(compact: { app.compactAction($0) })
            .with(adopt: { tab in if let ref = tab.session { app.startAdopt(ref) } })
    }
}

struct PaneContent: View {
    let app: AppModel
    let tab: PaneTab
    let focused: Bool

    var body: some View {
        switch tab.source {
        case .changes:
            ChangesView(model: app.changesModel(for: tab), context: app.changesContext(for: tab))
        case .files:
            FilesPane(app: app, tab: tab)
        case .log:
            GitLogView(model: app.logModel(for: tab))
        case .session, .shell:
            session
        }
    }

    @ViewBuilder private var session: some View {
        switch tab.mode {
        case .terminal:
            if let ref = tab.session, !ref.isLocal {
                EmptyState(.hosts, title: L.s("remote.pane.title"), message: L.s("remote.pane.message"))
                    .kitSurface(.surface)
            } else {
                TerminalPaneView(registry: app.terminals, tabId: tab.id, cwd: tab.cwd, command: tab.command, processId: tab.session.flatMap { app.session($0)?.processId }, palette: app.theme.terminalPalette, focused: focused, generation: app.mcpWatch.generation(of: tab.id))
                    .kitSurface(.well)
                    .safeAreaInset(edge: .bottom, spacing: 0) {
                        if app.freqBarVisible(tab) {
                            FreqCommandsBar(model: app.freqModel(for: tab), fill: { app.insertFreq(tabId: tab.id, $0) })
                        }
                    }
                    .overlay(alignment: .topTrailing) {
                        if app.terminals.isLiveHub(tab.id) {
                            TerminalMarksButton(registry: app.terminals, tabId: tab.id, revision: app.marksRevision).padding(Space.sm)
                        }
                    }
            }
        case .chat:
            let ref = tab.session ?? SessionRef(id: "")
            ChatView(items: app.chatItems(ref), session: ref, viewChanges: { app.viewDiff(ref) }, block: app.chatBlock(ref), send: { await app.sendChat($0, to: ref) })
                .task(id: app.planStamp(ref)) { await app.refreshPlan(ref) }
        }
    }
}

