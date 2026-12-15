import SwiftUI
import OrreryBridge
import OrreryUI
import FeatureRail
import FeatureWorkspace
import FeatureTerminal

public struct RootView: View {
    @Bindable var app: AppModel
    let onTitle: (String) -> Void

    public init(app: AppModel, onTitle: @escaping (String) -> Void) {
        self.app = app
        self.onTitle = onTitle
    }

    public var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 0) {
                RailView(
                    model: app.rail,
                    selectedSession: app.workspace.focusedSessionId,
                    loading: app.monitor.connection == .connecting && app.monitor.state.terminals.isEmpty,
                    actions: RailActions(
                        openSession: { app.openSession($0) },
                        search: { app.perform(.palette) },
                        inbox: { app.perform(.needsYou) },
                        settings: { app.perform(.nextTheme) },
                        help: {}
                    )
                )
                .hairline(.trailing)
                WorkspaceView(model: app.workspace, hooks: hooks) { tab, focused in
                    PaneContent(app: app, tab: tab, focused: focused)
                }
                .padding(Space.md)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .kitSurface(.canvas)
            }
            StatusBarView(app: app)
        }
        .kitSurface(.canvas)
        .overlay {
            if app.paletteOpen {
                CommandPalette(items: app.paletteItems()) { app.paletteOpen = false }
            }
        }
        .environment(app.theme)
        .preferredColorScheme(app.theme.palette.isDark ? .dark : .light)
        .onChange(of: app.monitor.state, initial: true) { app.refreshRail() }
        .onChange(of: app.monitor.isStale) { app.refreshRail() }
        .onChange(of: app.windowTitle, initial: true) { onTitle(app.windowTitle) }
        .onChange(of: app.theme.id) { app.terminals.retheme(app.theme.palette) }
        .task { app.start() }
    }

    private var hooks: WorkspaceHooks {
        WorkspaceHooks(
            header: { app.header(for: $0) },
            tabStatus: { app.status(for: $0) },
            newShell: { app.perform(.newShell) },
            splitRight: { app.perform(.splitRight) },
            closeTab: { app.closeTab($0) }
        )
    }
}

struct PaneContent: View {
    let app: AppModel
    let tab: PaneTab
    let focused: Bool

    var body: some View {
        switch tab.mode {
        case .terminal:
            TerminalPaneView(registry: app.terminals, tabId: tab.id, cwd: tab.cwd, palette: app.theme.palette, focused: focused)
                .kitSurface(.well)
        case .chat:
            let sid = tab.sessionId ?? ""
            let state = app.monitor.state
            ChatView(items: ChatTimeline.build(session: state.terminals[sid], agents: state.agents(of: sid), activity: state.activity(of: sid)))
        }
    }
}
