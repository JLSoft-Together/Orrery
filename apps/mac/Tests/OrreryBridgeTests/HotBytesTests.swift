import XCTest
import Synchronization
@testable import OrreryBridge

final class HotBytesTests: XCTestCase {
    func testDeliverRoutesByPaneAndUnregisterStopsIt() {
        let router = HotBytes()
        let a = Mutex<[UInt8]>([])
        let b = Mutex<[UInt8]>([])
        let ida = router.register { buf in a.withLock { $0 += Array(buf) } }
        let idb = router.register { buf in b.withLock { $0 += Array(buf) } }
        XCTAssertNotEqual(ida, idb)
        Array("one".utf8).withUnsafeBufferPointer { XCTAssertTrue(router.deliver(ida, $0)) }
        Array("two".utf8).withUnsafeBufferPointer { XCTAssertTrue(router.deliver(idb, $0)) }
        router.unregister(ida)
        Array("x".utf8).withUnsafeBufferPointer { XCTAssertFalse(router.deliver(ida, $0)) }
        XCTAssertEqual(String(decoding: a.withLock { $0 }, as: UTF8.self), "one")
        XCTAssertEqual(String(decoding: b.withLock { $0 }, as: UTF8.self), "two")
        XCTAssertEqual(router.count, 1)
    }

    func testRealCoreSendsPtyBytesThroughTheCAbiNotTheEventStream() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-hot-\(ProcessInfo.processInfo.processIdentifier)")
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
        try host.boot()
        let slot = CoreSlot()
        await slot.set(host)
        let hub = FfiTerminalHub(slot: slot)
        let hot = Mutex<[UInt8]>([])
        let router = HotBytes.shared
        let id = router.register { buf in hot.withLock { $0 += Array(buf) } }
        guard let session = await CoreLiveTests.within(.seconds(15), { await hub.openHot(.shell(cwd: dir.path), cols: 80, rows: 24, paneId: id) }) ?? nil else {
            router.unregister(id)
            return XCTFail("hub did not open")
        }
        let pane = session.pane
        let viaEvents = Mutex(0)
        let seen = await CoreLiveTests.within(.seconds(20)) { () -> Bool in
            let watcher = Task {
                for await ev in session.events {
                    if case .data(let bytes) = ev { viaEvents.withLock { $0 += bytes.count } }
                }
            }
            defer { watcher.cancel() }
            try? await Task.sleep(for: .milliseconds(500))
            pane.input(Array("echo hot-$((40+2))\n".utf8))
            while !Task.isCancelled {
                if String(decoding: hot.withLock { $0 }, as: UTF8.self).contains("hot-42") { return true }
                try? await Task.sleep(for: .milliseconds(50))
            }
            return false
        }
        XCTAssertEqual(seen, true)
        XCTAssertEqual(viaEvents.withLock { $0 }, 0)
        router.unregister(id)
        pane.kill()
        pane.detach()
        let after = hot.withLock { $0.count }
        try? await Task.sleep(for: .milliseconds(300))
        XCTAssertEqual(hot.withLock { $0.count }, after)
    }
}
