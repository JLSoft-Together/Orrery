import AppKit
import SwiftUI
import Observation
import OrreryBridge
@preconcurrency import OrreryFFI
import OrreryUI
import Router
import FeatureNotify
import FeatureOrbit

@MainActor
public final class AppController: NSObject {
    public private(set) var app: AppModel?
    public let core = CoreLifecycle()
    private let lookup = SessionLookup()
    private var main: MainWindowController?
    private var compactWindow: CompactWindowController?
    private var window: NSWindow? { main?.window }
    private let launchArgs = Array(CommandLine.arguments.dropFirst())
    private var menus: MenuController?
    private var toolbar: TitleToolbar?
    private var settingsWindow: SettingsWindow?
    private var poster: UserNotificationPoster?
    private var keyMonitor: Any?
    var statusMenu: StatusItemController?
    private var dock: DockController?
    private var replyInput: HubPaneInput?
    private var instance: InstanceHold?
    private var peerQuit = false
    private let links = LinkIntake()

    public override init() {
        super.init()
    }

    public func acquireInstance() {
        links.install()
        let env = ProcessInfo.processInfo.environment
        guard InstancePolicy.shouldAcquire(env: env, core: SourceFactory.kind(env) == .core) else { return }
        instance = InstanceGate.acquire(version: appVersion, args: Array(CommandLine.arguments.dropFirst()))
    }

    private var appVersion: String {
        InstancePolicy.version
    }

    private func handlePeer(_ action: InstanceEventAction) {
        switch action {
        case .show:
            reopen()
            NSApp.activate()
        case .quit:
            peerQuit = true
            NSApp.terminate(nil)
        }
    }

    public func launch() {
        let env = ProcessInfo.processInfo.environment
        let bundleId = Bundle.main.bundleIdentifier ?? "dev.ccm.orrery.shell.dev"
        L.language = UserDefaults.standard.string(forKey: Prefs.language).flatMap(AppLanguage.init(rawValue:)) ?? .system
        let zoomDir = InstancePolicy.dataDir(env: env, defaults: CoreEnv.processDefaults())
        let theme = ThemeStore(override: env["ORRERY_THEME"], zoomStore: zoomDir.map { SharedZoomStore(core: CoreZoomStore(dataDir: $0)) })
        let useCore = SourceFactory.kind(env) == .core
        let source = SourceFactory.make(environment: env, slot: useCore ? core.slot : nil)
        let cache = source is FixtureSource ? nil : SnapshotCache.standard(bundleId: bundleId)
        let monitor = MonitorStore(source: source, cache: cache, seed: cache?.load())
        let app = AppModel(
            monitor: monitor, theme: theme, hub: MachineHub.make(environment: env, localSink: useCore ? HubAnswerSink(input: HubPaneInput(hub: FfiTerminalHub(slot: core.slot), pid: lookup.pid)) : nil),
            git: GitSourceFactory.make(environment: env), files: FileSourceFactory.make(environment: env)
        )
        if source is FixtureSource {
            app.processes = RecordingProcessControl()
            app.installFixtureChannels()
        } else if useCore {
            let ffi = FfiChannels(slot: core.slot)
            app.channels.channels = GatewayChannels(base: ffi, domains: [ApiGateway(transport: ffi).prompts])
        }
        if env["ORRERY_SNAPSHOT_DIR"] == nil { LoginItem.retireLegacy() }
        app.settings.loginItem = (get: { LoginItem.get() }, set: { LoginItem.set($0) })
        self.app = app
        lookup.bind(app)
        let settings = SettingsWindow(app: app)
        settingsWindow = settings
        app.openSettingsWindow = { settings.show() }
        let window = makeWindow(app: app)
        compactWindow = makeCompact(app: app)
        let menus = MenuController(target: MenuTarget.make(app: app, window: window), specJson: { menuSpecJson(overridesJson: nil) })
        self.menus = menus
        menus.install()
        if useCore { replyInput = HubPaneInput(hub: FfiTerminalHub(slot: core.slot), pid: lookup.pid) }
        installNotifier(app: app, env: env)
        if useCore { startCore(app: app) }
        if env["ORRERY_SNAPSHOT_DIR"] == nil {
            installStatusMenu(app: app)
            LinkHandlerRegistrar.registerIfNeeded()
        }
        trackTheme()
        app.theme.onCodeFont = { [weak app] in app?.terminals.refreshFonts() }
        NSWorkspace.shared.notificationCenter.addObserver(forName: NSWorkspace.accessibilityDisplayOptionsDidChangeNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                self?.app?.theme.setOsReducedMotion(NSWorkspace.shared.accessibilityDisplayShouldReduceMotion)
            }
        }
        trackLanguage()
        NotificationCenter.default.addObserver(forName: NSApplication.didBecomeActiveNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                self?.app?.appBecameActive()
                self?.core.window(visible: self?.main?.isShown ?? false, focused: true)
            }
        }
        keyMonitor = NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .flagsChanged]) { [weak self] event in
            let flags = event.modifierFlags.intersection(.deviceIndependentFlagsMask).rawValue
            let isFlags = event.type == .flagsChanged
            let code = event.keyCode
            let consumed = MainActor.assumeIsolated { self?.handleKey(flags: NSEvent.ModifierFlags(rawValue: flags), flagsChanged: isFlags, keyCode: code) ?? false }
            return consumed ? nil : event
        }
        NotificationCenter.default.addObserver(forName: NSApplication.didResignActiveNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                self?.app?.appResigned()
                self?.core.window(visible: self?.window?.isVisible ?? false, focused: false)
            }
        }
        if WindowPolicy.showOnLaunch(args: launchArgs) {
            main?.show()
            NSApp.activate()
        }
        measureChrome()
        trackCompact()
        #if DEBUG
        DebugSnapshot.schedule(app: app, window: window, settings: settings, env: env)
        #endif
        E2EAttach.install(self)
        Task.detached(priority: .userInitiated) { FontRegistry.registerBundled() }
    }

    private func handleKey(flags mods: NSEvent.ModifierFlags, flagsChanged: Bool, keyCode: UInt16) -> Bool {
        guard let app else { return false }
        if flagsChanged {
            if !mods.contains(.control) { app.controlReleased() }
            if !mods.contains(.control) || !mods.contains(.option) { app.projectModifiersReleased() }
            return false
        }
        guard keyCode == 48, mods.contains(.control), !mods.contains(.command), !mods.contains(.option) else { return false }
        if mods.contains(.shift) { app.previousOverview() } else { app.perform(.overview) }
        return true
    }

    public func reopen() {
        main?.show()
    }

    public func reopenIfNoVisibleWindows(_ hasVisible: Bool) {
        if WindowPolicy.reopen(hasVisibleWindows: hasVisible) == .showMain { reopen() }
    }

    public func terminate() {
        main?.saveBounds()
        settingsWindow?.saveSize()
        app?.stop()
        instance?.release()
    }

    public func shouldTerminate() -> NSApplication.TerminateReply {
        if let app, ProcessInfo.processInfo.environment["ORRERY_SNAPSHOT_DIR"] == nil, !peerQuit, !QuitGuard.confirm(running: app.runningPaneCount) { return .terminateCancel }
        statusMenu?.remove()
        return core.requestQuit { [weak self] in self?.app?.stop() }
    }

    private func installStatusMenu(app: AppModel) {
        let dock = DockController()
        self.dock = dock
        let actions = StatusItemActions(
            open: { [weak self] in self?.reopen() },
            compact: { [weak self] in self?.compactWindow?.show() },
            logs: { [weak self] in
                guard let dir = self?.core.dataDir else { return }
                NSWorkspace.shared.open(URL(fileURLWithPath: dir))
            },
            openSession: { [weak self] ref in
                self?.reopen()
                self?.app?.openSession(ref)
            }
        )
        statusMenu = StatusItemController(app: app, dock: dock, actions: actions)
        trackWaiting()
    }

    private func trackWaiting() {
        guard let app else { return }
        withObservationTracking {
            _ = app.rail.tree
        } onChange: { [weak self] in
            Task { @MainActor in
                self?.statusMenu?.refresh()
                self?.trackWaiting()
            }
        }
    }

    private func startCore(app: AppModel) {
        app.useHub(FfiTerminalHub(slot: core.slot))
        app.toasts.port = FfiToastPort(slot: core.slot)
        let hooks = makeHooks(app: app)
        let events = InstanceEvents { [weak self] action in
            Task { @MainActor in self?.handlePeer(action) }
        }
        core.start(hooks: hooks, version: appVersion, args: Array(CommandLine.arguments.dropFirst()), instance: instance, events: events) { error in
            CoreLog.line("error", "core boot failed")
            CoreLifecycle.alert(error)
        }
        core.window(visible: main?.isShown ?? false, focused: main?.isShown ?? false)
        offerMove()
        let slot = core.slot
        Task { @MainActor [links, weak app] in
            guard let host = await slot.wait() else { return }
            links.attach { host.handle.noticeAction(actionId: $0) }
            host.forwardChannelEvents([ChannelEventBridge.updateEvent]) { [weak app] in app?.channels.emit($0) }
        }
    }

    private func offerMove() {
        guard let dir = InstancePolicy.dataDir(env: ProcessInfo.processInfo.environment, defaults: CoreEnv.processDefaults()) else { return }
        let env = SystemMoveEnv(dataDir: URL(fileURLWithPath: dir))
        guard MoveToApplications.shouldOffer(packaged: env.packaged, bundle: env.bundle, home: env.home, asked: env.markerExists) else { return }
        let texts = MoveTexts(
            title: HostL10n.t("host.move.title"), detail: HostL10n.t("host.move.detail"),
            confirm: HostL10n.t("host.move.confirm"), later: HostL10n.t("host.move.later")
        )
        DispatchQueue.main.asyncAfter(deadline: .now() + 1) { MoveToApplications.offer(env: env, texts: texts, now: UInt64(Date().timeIntervalSince1970)) }
    }

    private func makeHooks(app: AppModel) -> MacUiHooks {
        var hooks = MacUiHooks(
            show: { [weak self] in
                self?.window?.makeKeyAndOrderFront(nil)
                NSApp.activate()
            },
            settings: { [weak self] in self?.settingsWindow?.show() },
            quit: { NSApp.terminate(nil) }
        )
        hooks.notice = { [weak self] n in
            guard let poster = self?.poster, self?.app?.settings.notifications ?? false else { return }
            Task { await poster.post(notice: NoticeMapping.notice(n)) }
        }
        hooks.withdraw = { [weak self] tag in self?.poster?.withdraw(tag: tag) }
        hooks.tray = { [weak self] in self?.statusMenu?.refresh() }
        hooks.badge = { [weak self] count, _ in self?.dock?.setBadge(count: Int(count)) }
        hooks.toasts = { [weak self] rows in self?.app?.setCoreToasts(rows) }
        return hooks
    }

    private func makeWindow(app: AppModel) -> NSWindow {
        let bar = TitleToolbar(app: app)
        toolbar = bar
        let root = RootView(app: app) { [weak self] title in self?.window?.title = title }
        let controller = MainWindowController(
            content: NSHostingView(rootView: root),
            background: app.theme.palette.canvas.nsColor,
            appearance: NSAppearance(named: app.theme.palette.isDark ? .darkAqua : .aqua),
            toolbar: bar.makeToolbar(),
            port: CoreBoundsPort(
                dataDir: InstancePolicy.dataDir(env: ProcessInfo.processInfo.environment, defaults: CoreEnv.processDefaults()),
                live: { [core] in core.liveHandle.map { FfiLiveBounds(handle: $0) } }
            ),
            onVisibility: { [weak self] visible, focused in self?.core.window(visible: visible, focused: focused) },
            onChrome: { [weak self] in self?.measureChrome() }
        )
        main = controller
        return controller.window
    }

    private func makeCompact(app: AppModel) -> CompactWindowController {
        let controller = CompactWindowController(
            make: { [weak self] in
                let view = CompactView(model: app.orbit, actions: app.compactActions) {
                    self?.compactWindow?.close()
                    self?.reopen()
                }
                .kitSurface(.canvas)
                .themed(app.theme)
                .environment(app.clock)
                .preferredColorScheme(app.theme.palette.isDark ? .dark : .light)
                return NSHostingView(rootView: view)
            },
            style: { (app.theme.palette.canvas.nsColor, NSAppearance(named: app.theme.palette.isDark ? .darkAqua : .aqua)) },
            title: { L.s("compact.title") }
        )
        return controller
    }

    private func trackCompact() {
        guard let app else { return }
        withObservationTracking {
            _ = app.compact
        } onChange: { [weak self] in
            Task { @MainActor in
                guard let self, let app = self.app else { return }
                if app.compact {
                    app.compact = false
                    self.compactWindow?.show()
                }
                self.trackCompact()
            }
        }
    }

    private func measureChrome() {
        guard let app, let window else { return }
        let height = window.frame.height - window.contentLayoutRect.height
        let full = window.styleMask.contains(.fullScreen)
        let lights = window.standardWindowButton(.zoomButton).map { $0.frame.maxX + Space.xl } ?? Size.trafficLights
        app.chrome = TitleChrome(height: full || height < Size.titleBar ? Size.titleBar : height, leading: full ? Space.xl : lights)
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
                self.settingsWindow?.retheme()
                self.compactWindow?.retheme()
                self.trackTheme()
            }
        }
    }

    private func trackLanguage() {
        guard let app else { return }
        withObservationTracking {
            _ = app.languageRevision
        } onChange: { [weak self] in
            Task { @MainActor in
                guard let self, let window = self.window else { return }
                self.menus?.install()
                if let bar = self.toolbar { window.toolbar = bar.makeToolbar() }
                self.settingsWindow?.relocalize()
                self.compactWindow?.retitle()
                HostL10n.invalidate()
                self.statusMenu?.relabel()
                self.trackLanguage()
            }
        }
    }

    private func installNotifier(app: AppModel, env: [String: String]) {
        guard env["ORRERY_SOURCE"] != "fixture", env["ORRERY_SNAPSHOT_DIR"] == nil, Bundle.main.bundleIdentifier != nil else { return }
        let poster = UserNotificationPoster { [weak self] ref, changes in
            guard let self, let app = self.app else { return }
            self.window?.makeKeyAndOrderFront(nil)
            NSApp.activate()
            if changes { app.viewDiff(ref) } else { app.openSession(ref) }
        }
        poster.onReply = { [weak self] ref, text in
            guard let self, let input = self.replyInput else { return }
            let target = self.app?.noticeTarget(for: ref)
            let notice = FfiNoticeReply(slot: self.core.slot)
            Task {
                if let target, let paneKey = target.paneKey, await notice.send(paneKey: paneKey, itemId: target.id, stamp: target.stamp, text: text) { return }
                _ = await input.reply(text, session: ref)
            }
        }
        poster.onNoticeAction = { [weak self] link in
            switch NoticeLinkRoute.decide(link) {
            case .web(let u): NSWorkspace.shared.open(u)
            case .core: self?.links.receive(link)
            case .reveal:
                self?.reopen()
                NSApp.activate()
            }
        }
        poster.onNoticeReply = { [weak self, weak poster] request in
            guard let self else { return }
            let notice = FfiNoticeReply(slot: self.core.slot)
            Task {
                let sent = await notice.send(paneKey: request.paneKey, itemId: request.itemId, stamp: request.stamp, text: request.text)
                if !sent { await poster?.post(notice: NoticeMapping.replyRefused()) }
            }
        }
        poster.onAuthorization = { [weak self] allowed in
            self?.app?.settings.notificationsBlocked = !allowed
            if !allowed { _ = NSApp.requestUserAttention(.informationalRequest) }
        }
        self.poster = poster
        let settings = app.settings
        app.notifier = Notifier(poster: poster, enabled: { settings.notifications }, appActive: { NSApp.isActive })
    }

}

