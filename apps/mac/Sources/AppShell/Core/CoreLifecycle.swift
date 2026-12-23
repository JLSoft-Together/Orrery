import AppKit
import OrreryBridge
@preconcurrency import OrreryFFI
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
    private let live = Mutex<CoreHandle?>(nil)

    public init() {}

    nonisolated var liveHandle: CoreHandle? { live.withLock { $0 } }

    func start(hooks: MacUiHooks, version: String, args: [String], instance: InstanceHold?, events: InstanceEvents, plan: CoreLaunchPlan = CoreLaunchPlan(), failed: @escaping @MainActor (CoreBootError) -> Void) {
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
                    host = try await CoreHost.prepare(version: version, args: args, env: env, keychain: CoreEnv.keychain(CoreEnv.identity, env: ProcessInfo.processInfo.environment))
                } catch {
                    return .failure(error)
                }
                plan.afterPrepare(host)
                host.attach(ui: ui, fx: fx)
                do throws(CoreBootError) {
                    try host.boot()
                } catch {
                    host.shutdown()
                    return .failure(error)
                }
                plan.afterBoot(host)
                instance?.publish(core: host, events: events)
                return .success(host)
            }.value
            switch result {
            case .success(let host):
                self?.host = host
                self?.live.withLock { $0 = host.handle }
                await slot.set(host)
            case .failure(let error):
                await slot.fail()
                failed(error)
            }
        }
    }

    var dataDir: String? { host?.dataDir }

    var isUp: Bool { host != nil }

    func confirmQuit(_ done: @escaping @MainActor @Sendable (Bool) -> Void) -> Bool {
        host?.confirmQuit(done) ?? false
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
            HotBytes.shared.shutdown()
            return .terminateNow
        case .later:
            quitting = true
            before()
            HotBytes.shared.shutdown()
            let host = host
            live.withLock { $0 = nil }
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
        case .portInUse:
            let port = CoreEnv.resolvedPort(env: ProcessInfo.processInfo.environment, defaults: CoreEnv.processDefaults())
            alert.informativeText = port.map { FirstRun.message(.portInUse($0)) } ?? L.s("host.portInUse")
        case .start(let why), .config(let why), .unavailable(let why): alert.informativeText = L.f("host.startFailed", why)
        }
        alert.runModal()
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
        return await MainActor.run { app?.inputPid(ref) }
    }
}
