import AppKit
import Foundation
import OrreryBridge
@preconcurrency import OrreryFFI
import Synchronization

public struct E2EEnv: Equatable, Sendable {
    public static let minToken = 16
    public static let infoFile = "e2e.json"

    public var token: String
    public var port: UInt16
    public var outDir: URL
    public var allowOsInput: Bool
    public var allowAgentInput: Bool

    public static func parse(_ get: (String) -> String?) -> E2EEnv? {
        guard let token = get("ORRERY_E2E_TOKEN"), token.count >= minToken else { return nil }
        let out = get("ORRERY_E2E_OUT").flatMap { $0.isEmpty ? nil : $0 }
        return E2EEnv(
            token: token,
            port: get("ORRERY_E2E_PORT").flatMap { UInt16($0) } ?? 0,
            outDir: out.map { URL(fileURLWithPath: $0, isDirectory: true) } ?? URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("orrery-e2e-out", isDirectory: true),
            allowOsInput: get("ORRERY_E2E_ALLOW_OS_INPUT") == "1",
            allowAgentInput: get("ORRERY_E2E_ALLOW_AGENT_INPUT") == "1"
        )
    }

    public static func writeInfo(dir: URL, port: UInt16, pid: Int32) throws {
        let body = E2EJSON.text(.obj(["port": .number(Double(port)), "pid": .number(Double(pid))]))
        let tmp = dir.appendingPathComponent("\(infoFile).tmp")
        try body.write(to: tmp, atomically: false, encoding: .utf8)
        let dest = dir.appendingPathComponent(infoFile)
        if FileManager.default.fileExists(atPath: dest.path) { try FileManager.default.removeItem(at: dest) }
        try FileManager.default.moveItem(at: tmp, to: dest)
    }
}

public final class E2EServerHandle: Sendable {
    let server: E2eServerFfi
    let clock: E2EFrameClock
    public var port: UInt16 { server.port() }

    init(server: E2eServerFfi, clock: E2EFrameClock) {
        self.server = server
        self.clock = clock
    }

    public func stop() {
        clock.stop()
        server.stop()
    }
}

public enum E2ELauncher {
    @MainActor
    public static func start(env: E2EEnv, dataDir: String, hooks: E2EHostHooks, version: String) -> E2EServerHandle? {
        guard e2eCompiled() else { return nil }
        let slot = Mutex<E2eServerFfi?>(nil)
        let clock = E2EFrameClock { seq, t in slot.withLock { $0 }?.emitFrame(seq: seq, t: t) }
        let ui = AppKitUI(outDir: env.outDir, agentFocusProbe: hooks.agentFocus ?? { false })
        let router = E2ERouter(ui: ui, hooks: hooks, metrics: E2EMetrics(clock: clock))
        #if DEBUG
        let build = "debug"
        #else
        let build = "qa"
        #endif
        let adapter = E2EAdapter(router: router, version: version, build: build, core: hooks.coreHandle)
        let cfg = E2eConfigDto(token: env.token, dataDir: dataDir, port: env.port, allowOsInput: env.allowOsInput, allowAgentInput: env.allowAgentInput)
        do {
            let server = try e2eStart(cfg: cfg, adapter: adapter)
            slot.withLock { $0 = server }
            try E2EEnv.writeInfo(dir: URL(fileURLWithPath: dataDir, isDirectory: true), port: server.port(), pid: getpid())
            clock.start()
            return E2EServerHandle(server: server, clock: clock)
        } catch {
            FileHandle.standardError.write(Data("orrery-mac e2e: bridge off: \(error)\n".utf8))
            return nil
        }
    }
}
