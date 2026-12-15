import AppKit
import OrreryBridge
import OrreryUI
@preconcurrency import OrreryFFI

private final class AskQuit: InstanceAskCallback {
    func askQuit(peer: PeerHelloDto) -> Bool {
        if Thread.isMainThread { return MainActor.assumeIsolated { InstanceGate.ask(peer) } }
        return DispatchQueue.main.sync { MainActor.assumeIsolated { InstanceGate.ask(peer) } }
    }
}

final class InstanceEvents: InstanceEventCallback {
    private let handler: @Sendable (InstanceEventAction) -> Void

    init(handler: @escaping @Sendable (InstanceEventAction) -> Void) {
        self.handler = handler
    }

    func onEvent(event: CtlEventDto) {
        handler(InstancePolicy.eventAction(for: event))
    }
}

public final class InstanceHold: @unchecked Sendable {
    let ffi: InstanceFfi

    init(_ ffi: InstanceFfi) {
        self.ffi = ffi
    }

    func publish(core: CoreHost, events: InstanceEvents) {
        do {
            try ffi.publish(core: core.handle, events: events)
        } catch {
            CoreLog.line("error", "instance publish failed")
        }
    }

    func release() {
        ffi.release()
    }
}

public enum InstanceGate {
    @MainActor
    public static func acquire(version: String, args: [String]) -> InstanceHold? {
        let env = ProcessInfo.processInfo.environment
        let apps = NSRunningApplication.runningApplications(withBundleIdentifier: InstancePolicy.legacyBundle)
        let req = InstanceRequestDto(
            dataDir: InstancePolicy.dataDir(env: env, defaults: CoreEnv.processDefaults()),
            channel: InstancePolicy.channel,
            version: version,
            args: args,
            legacyRunning: InstancePolicy.legacyRunning(apps.map(\.bundleIdentifier))
        )
        let start: InstanceStartDto
        do {
            start = try instanceAcquire(req: req, ask: AskQuit())
        } catch {
            CoreLog.line("error", "instance acquire failed")
            return nil
        }
        switch InstancePolicy.action(for: start.kind) {
        case .keep:
            return start.instance.map(InstanceHold.init)
        case .exitSilently:
            exit(0)
        case .alertAndExit(let key):
            let alert = NSAlert()
            alert.alertStyle = .warning
            alert.messageText = "Orrery"
            alert.informativeText = L.s(key)
            alert.runModal()
            exit(0)
        }
    }

    @MainActor
    static func ask(_ peer: PeerHelloDto) -> Bool {
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = L.s("instance.askQuit.title")
        alert.informativeText = L.f("instance.askQuit.message", peer.channel, peer.version)
        alert.addButton(withTitle: L.s("instance.askQuit.confirm"))
        alert.addButton(withTitle: L.s("action.cancel"))
        return alert.runModal() == .alertFirstButtonReturn
    }
}
