import AppKit
import E2EBridge
import Foundation
import OrreryBridge
import OrreryUI
import Router

#if ORRERY_E2E
@MainActor
enum E2EAgentSeed {
    static let binKey = "ORRERY_E2E_AGENT_BIN"
    static let preset = "claude"
    static let modeFile = "e2e-agent-mode"
    static let readyLine = "fake agent ready"
    static let modes = ["waiting", "idle"]
    static let stepWait = Duration.seconds(12)

    static func standIn(env: [String: String]) throws(E2EFailure) -> URL {
        guard let bin = env[binKey], bin.hasPrefix("/") else { throw .unsupported("seed agent needs \(binKey)") }
        let found = (env["PATH"] ?? "").split(separator: ":").map { "\($0)/\(preset)" }.first { FileManager.default.isExecutableFile(atPath: $0) }
        guard found == "\(bin)/\(preset)" else { throw .unsupported("seed agent: the stand-in is not the first \(preset) on PATH") }
        return URL(fileURLWithPath: bin)
    }

    static func prepare(env: [String: String], mode: String) throws(E2EFailure) {
        guard modes.contains(mode) else { throw .badArgs("seed agent status must be waiting or idle") }
        let claude = try E2EMonitorSeed.sandboxClaudeDir(env: env)
        _ = try standIn(env: env)
        do {
            try Data(mode.utf8).write(to: claude.appendingPathComponent(modeFile), options: .atomic)
        } catch {
            throw .badArgs("seed agent: cannot write the mode file")
        }
    }

    static func count(_ mode: String, app: AppModel) -> Int {
        app.monitor.state.snapshot.terminals.filter { "\($0.status)" == mode }.count
    }

    static func wait(_ what: String, _ done: () -> Bool) async throws(E2EFailure) {
        let deadline = ContinuousClock.now + stepWait
        while !done() {
            guard ContinuousClock.now < deadline else { throw E2EFailure(.timeout, "seed agent: \(what)", timeoutMs: 12_000) }
            try? await Task.sleep(for: .milliseconds(100))
        }
    }

    static func lookAway(app: AppModel) async throws(E2EFailure) {
        NSApp.hide(nil)
        try await wait("the app stayed in front") { !NSApp.isActive }
    }

    static func start(tab: String, cwd: String, mode: String, app: AppModel) async throws(E2EFailure) -> JSONValue {
        let before = count(mode, app: app)
        let working = count("working", app: app)
        if mode == "waiting" { try await lookAway(app: app) }
        let palette = app.theme.terminalPalette
        app.terminals.spawnNow(tab, open: .agent(preset: preset, cwd: cwd, model: nil), cwd: cwd, command: preset, palette: palette)
        try await wait("agent pane did not start") { app.terminals.isLiveHub(tab) && app.terminals.paneId(tab) != nil }
        try await wait("agent did not draw") { app.terminals.tail(tab, lines: Int.max).contains { $0.contains(readyLine) } }
        if mode == "waiting" { try await wait("session never showed working") { count("working", app: app) > working } }
        try await wait("session never became \(mode)") { count(mode, app: app) > before }
        return .obj(["pane": .string(tab), "hubPane": .string(app.terminals.paneId(tab) ?? ""), "cwd": .string(cwd), "status": .string(mode)])
    }
}
#endif
