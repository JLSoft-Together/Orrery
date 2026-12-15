import AppKit
import OrreryBridge
import OrreryUI
import Router
import Synchronization

@MainActor
public final class CoreLifecycle {
    public enum Quit: Equatable, Sendable {
        case now, later, ignore
    }

    public let slot = CoreSlot()
    private var host: CoreHost?
    private var ui: MacUi?
    private var quitting = false
    private var booting: Task<Void, Never>?

    public init() {}

    func start(hooks: MacUiHooks, version: String, args: [String], failed: @escaping @MainActor (CoreBootError) -> Void) {
        guard booting == nil else { return }
        let slot = slot
        let ui = MacUi(hooks: hooks)
        let fx = MacEffects(hooks: hooks)
        self.ui = ui
        booting = Task { [weak self] in
            let result = await Task.detached(priority: .userInitiated) { () -> Result<CoreHost, CoreBootError> in
                let env = CoreEnv.processDefaults()
                CoreLog.adoptLoginShellPath()
                let host: CoreHost
                do throws(CoreBootError) {
                    host = try await CoreHost.prepare(version: version, args: args, env: env)
                } catch {
                    return .failure(error)
                }
                host.attach(ui: ui, fx: fx)
                do throws(CoreBootError) {
                    try host.boot()
                } catch {
                    host.shutdown()
                    return .failure(error)
                }
                return .success(host)
            }.value
            switch result {
            case .success(let host):
                self?.host = host
                await slot.set(host)
            case .failure(let error):
                await slot.fail()
                failed(error)
            }
        }
    }

    func window(visible: Bool, focused: Bool) {
        ui?.setWindow(visible: visible, focused: focused)
    }

    public nonisolated static func decide(quitting: Bool, hasHost: Bool) -> Quit {
        if quitting { return .ignore }
        return hasHost ? .later : .now
    }

    public func requestQuit(before: @escaping @MainActor () -> Void) -> NSApplication.TerminateReply {
        switch Self.decide(quitting: quitting, hasHost: host != nil) {
        case .ignore:
            return .terminateLater
        case .now:
            quitting = true
            booting?.cancel()
            before()
            return .terminateNow
        case .later:
            quitting = true
            before()
            let host = host
            Task.detached(priority: .userInitiated) {
                host?.shutdown()
                RunLoop.main.perform(inModes: [.common]) {
                    MainActor.assumeIsolated { NSApp.reply(toApplicationShouldTerminate: true) }
                }
            }
            return .terminateLater
        }
    }

    static func alert(_ error: CoreBootError) {
        let alert = NSAlert()
        alert.alertStyle = .critical
        alert.messageText = "Orrery"
        switch error {
        case .portInUse: alert.informativeText = L.s("host.portInUse")
        case .start(let why), .config(let why), .unavailable(let why): alert.informativeText = L.f("host.startFailed", why)
        }
        alert.runModal()
    }
}

public enum SingleInstance {
    public static func others(_ running: [(pid: Int32, bundle: String?)], me: Int32, bundle: String) -> [Int32] {
        running.filter { $0.pid != me && $0.bundle == bundle }.map(\.pid)
    }

    @MainActor
    public static func handOff() -> Bool {
        guard let bundle = Bundle.main.bundleIdentifier else { return false }
        let me = ProcessInfo.processInfo.processIdentifier
        let apps = NSRunningApplication.runningApplications(withBundleIdentifier: bundle)
        let pids = others(apps.map { (pid: $0.processIdentifier, bundle: $0.bundleIdentifier) }, me: me, bundle: bundle)
        guard let first = pids.first, let other = apps.first(where: { $0.processIdentifier == first }) else { return false }
        other.activate()
        return true
    }
}

final class SessionLookup: Sendable {
    private struct Box {
        weak var app: AppModel?
    }

    private let box = Mutex(Box())

    func bind(_ app: AppModel) {
        box.withLock { $0.app = app }
    }

    @Sendable func pid(_ ref: SessionRef) async -> Int? {
        let app = box.withLock { $0.app }
        return await MainActor.run { app?.session(ref)?.processId }
    }
}
