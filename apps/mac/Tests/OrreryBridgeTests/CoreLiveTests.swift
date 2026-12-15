import XCTest
@testable import OrreryBridge

final class CoreLiveTests: XCTestCase {
    static func within<T: Sendable>(_ limit: Duration, _ work: @escaping @Sendable () async -> T) async -> T? {
        await withTaskGroup(of: T?.self) { group in
            group.addTask { await work() }
            group.addTask {
                try? await Task.sleep(for: limit)
                return nil
            }
            let first = await group.next() ?? nil
            group.cancelAll()
            return first
        }
    }

    func testRealCoreFeedsTheMonitorAndThePtyHubThroughTheFfi() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-live-\(ProcessInfo.processInfo.processIdentifier)")
        try? FileManager.default.removeItem(at: dir)
        try FileManager.default.createDirectory(at: dir.appendingPathComponent("claude/projects"), withIntermediateDirectories: true)
        let port = Int.random(in: 47100...47900)
        CoreEnv.apply([
            "CCM_DATA_DIR": dir.path, "CCM_PORT": String(port), "CLAUDE_CONFIG_DIR": dir.appendingPathComponent("claude").path,
            "CCM_CODEX": "0", "CCM_DEEPSEEK": "0", "CCM_VERIFY_PROCESSES": "0",
        ])
        let host = try await CoreHost.prepare(version: "9.9.9", args: [])
        defer {
            host.shutdown()
            try? FileManager.default.removeItem(at: dir)
        }
        XCTAssertEqual(URL(fileURLWithPath: host.dataDir).standardizedFileURL, dir.standardizedFileURL)
        try host.boot()
        let slot = CoreSlot()
        await slot.set(host)
        let source = FfiCoreSource(slot: slot)
        let seen = await Self.within(.seconds(20)) { () -> Bool in
            var live = false
            var snapshot = false
            for await update in source.updates() {
                switch update {
                case .state(.live): live = true
                case .message(let m): snapshot = snapshot || m.events.contains { if case .snapshot = $0 { true } else { false } }
                default: break
                }
                if live && snapshot { return true }
            }
            return false
        }
        XCTAssertEqual(seen, true)
        await source.send(MonitorWire.resyncMessage())
        let hub = FfiTerminalHub(slot: slot)
        let owners = await hub.owners([Int(ProcessInfo.processInfo.processIdentifier)])
        XCTAssertTrue(owners.isEmpty)
        guard let session = await Self.within(.seconds(15), { await hub.open(.shell(cwd: dir.path), cols: 80, rows: 24) }) ?? nil else { return }
        let pane = session.pane
        let echoed = await Self.within(.seconds(20)) { () -> Bool in
            var text = ""
            for await ev in session.events {
                switch ev {
                case .ready: pane.input(Array("echo mac-ffi-$((40+2))\n".utf8))
                case .data(let bytes):
                    text += String(decoding: bytes, as: UTF8.self)
                    if text.contains("mac-ffi-42") { return true }
                case .exit, .gone, .closed: return false
                default: break
                }
            }
            return false
        }
        pane.kill()
        pane.detach()
        XCTAssertEqual(echoed, true)
    }
}
