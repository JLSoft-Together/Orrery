import E2EBridge
import Foundation
import OrreryBridge

#if ORRERY_E2E
enum E2EMonitorSeed {
    static let names = ["payments api", "billing worker", "payments web"]
    static let standInSeconds = "120"

    static func sandboxClaudeDir(env: [String: String]) throws(E2EFailure) -> URL {
        guard let data = env["CCM_DATA_DIR"], let claude = env["CLAUDE_CONFIG_DIR"], !data.isEmpty, !claude.isEmpty else {
            throw .forbidden("seed monitor needs a sandbox data dir and claude dir")
        }
        let dataDir = URL(fileURLWithPath: data).standardizedFileURL
        let claudeDir = URL(fileURLWithPath: claude).standardizedFileURL
        guard claudeDir.deletingLastPathComponent().path == dataDir.deletingLastPathComponent().path,
              FileManager.default.fileExists(atPath: dataDir.appendingPathComponent(".orrery-e2e-sandbox").path)
        else { throw .forbidden("seed monitor only writes inside the e2e sandbox") }
        return claudeDir
    }

    static func standIn() throws -> Int {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/bin/sleep")
        process.arguments = [standInSeconds]
        try process.run()
        return Int(process.processIdentifier)
    }

    static func run(env: [String: String], now: Date = Date(), spawn: () throws -> Int = standIn) throws(E2EFailure) -> JSONValue {
        let claude = try sandboxClaudeDir(env: env)
        let sessions = claude.appendingPathComponent("sessions")
        let ms = Int(now.timeIntervalSince1970 * 1000)
        do {
            try FileManager.default.createDirectory(at: sessions, withIntermediateDirectories: true)
            for (i, name) in names.enumerated() {
                let pid = try spawn()
                let record: [String: Any] = [
                    "pid": pid, "sessionId": "00000000-0000-4000-8000-00000000000\(i + 1)", "cwd": claude.path,
                    "startedAt": ms - 60_000, "kind": "interactive", "entrypoint": "cli", "name": name,
                    "nameSource": "user", "status": "idle", "updatedAt": ms, "statusUpdatedAt": ms,
                ]
                try JSONSerialization.data(withJSONObject: record).write(to: sessions.appendingPathComponent("\(pid).json"), options: .atomic)
            }
        } catch {
            throw .badArgs("seed monitor could not write the fixture")
        }
        return .obj(["sessions": .number(Double(names.count)), "panes": .number(0)])
    }
}
#endif
