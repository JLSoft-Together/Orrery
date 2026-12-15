import AppKit
import SwiftUI
import Observation
import OrreryBridge
import OrreryUI
import Router

@MainActor
public final class AppController: NSObject, NSWindowDelegate {
    public private(set) var app: AppModel?
    private var window: NSWindow?
    private var menuTarget: MenuTarget?

    public override init() {
        super.init()
    }

    public func launch() {
        let env = ProcessInfo.processInfo.environment
        let bundleId = Bundle.main.bundleIdentifier ?? "dev.ccm.orrery.shell"
        let theme = ThemeStore(override: env["ORRERY_THEME"])
        let source = SourceFactory.make(environment: env)
        let cache = source is FixtureSource ? nil : SnapshotCache.standard(bundleId: bundleId)
        let monitor = MonitorStore(source: source, cache: cache, seed: cache?.load())
        let app = AppModel(monitor: monitor, theme: theme, hub: MachineHub.make(environment: env))
        self.app = app
        let window = makeWindow(app: app)
        self.window = window
        let target = MenuTarget(app: app, window: window)
        menuTarget = target
        NSApp.mainMenu = MainMenu.build(target: target)
        trackTheme()
        window.makeKeyAndOrderFront(nil)
        measureChrome()
        NSApp.activate()
        #if DEBUG
        DebugSnapshot.schedule(app: app, window: window, env: env)
        #endif
        Task.detached(priority: .userInitiated) { FontRegistry.registerBundled() }
    }

    public func reopen() {
        window?.makeKeyAndOrderFront(nil)
    }

    public func terminate() {
        app?.stop()
    }

    private func makeWindow(app: AppModel) -> NSWindow {
        let w = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 1360, height: 860),
            styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView],
            backing: .buffered,
            defer: false
        )
        w.title = "Orrery"
        w.minSize = NSSize(width: 420, height: 480)
        w.isReleasedWhenClosed = false
        w.collectionBehavior.insert(.fullScreenPrimary)
        w.tabbingMode = .disallowed
        w.delegate = self
        w.backgroundColor = app.theme.palette.canvas.nsColor
        w.appearance = NSAppearance(named: app.theme.palette.isDark ? .darkAqua : .aqua)
        let root = RootView(app: app) { [weak w] title in w?.title = title }
        w.titlebarAppearsTransparent = true
        w.titleVisibility = .hidden
        w.toolbar = NSToolbar(identifier: "orrery.main")
        w.toolbarStyle = .unifiedCompact
        w.contentView = NSHostingView(rootView: root)
        w.center()
        return w
    }

    private func measureChrome() {
        guard let app, let window else { return }
        let height = window.frame.height - window.contentLayoutRect.height
        let full = window.styleMask.contains(.fullScreen)
        let lights = window.standardWindowButton(.zoomButton).map { $0.frame.maxX + Space.xl } ?? Size.trafficLights
        app.chrome = TitleChrome(height: full || height < Size.titleBar ? Size.titleBar : height, leading: full ? Space.xl : lights)
    }

    public func windowDidEnterFullScreen(_ notification: Notification) {
        measureChrome()
    }

    public func windowDidExitFullScreen(_ notification: Notification) {
        measureChrome()
    }

    private func trackTheme() {
        guard let app, let window else { return }
        withObservationTracking {
            _ = app.theme.palette
        } onChange: { [weak self] in
            Task { @MainActor in
                guard let self, let app = self.app else { return }
                window.backgroundColor = app.theme.palette.canvas.nsColor
                window.appearance = NSAppearance(named: app.theme.palette.isDark ? .darkAqua : .aqua)
                self.trackTheme()
            }
        }
    }

    public func windowShouldClose(_ sender: NSWindow) -> Bool {
        sender.orderOut(nil)
        return false
    }
}

