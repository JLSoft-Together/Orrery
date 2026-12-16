import XCTest
@preconcurrency import OrreryFFI
@testable import E2EBridge
import OrreryBridge

@MainActor
final class LiveBridgeTests: XCTestCase {
    static let token = "live-token-0123456789"

    func start(_ ui: FakeUI, token: String = LiveBridgeTests.token, sandbox: Bool = true) throws -> (E2eServerFfi, URL) {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("e2e-live-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        if sandbox { try Data().write(to: dir.appendingPathComponent(".orrery-e2e-sandbox")) }
        let adapter = E2EAdapter(router: makeRouter(ui), version: "9.9.9", build: "debug")
        let cfg = E2eConfigDto(token: token, dataDir: dir.path, port: 0, allowOsInput: false, allowAgentInput: false)
        return (try e2eStart(cfg: cfg, adapter: adapter), dir)
    }

    func socket(_ port: UInt16, token: String = LiveBridgeTests.token) -> URLSessionWebSocketTask {
        var req = URLRequest(url: URL(string: "ws://127.0.0.1:\(port)/e2e")!)
        req.setValue("orrery.e2e.\(token)", forHTTPHeaderField: "Sec-WebSocket-Protocol")
        let task = URLSession(configuration: .ephemeral).webSocketTask(with: req)
        task.resume()
        return task
    }

    func call(_ ws: URLSessionWebSocketTask, _ id: Int, _ cmd: String, _ args: String = "{}") async throws -> JSONValue {
        try await ws.send(.string(#"{"id":\#(id),"cmd":"\#(cmd)","args":\#(args)}"#))
        while true {
            guard case .string(let s) = try await ws.receive(), let v = E2EJSON.parse(s) else { continue }
            if v["id"]?.int == id { return v }
        }
    }

    func testCompiledWithE2eFeature() {
        XCTAssertTrue(e2eCompiled())
    }

    func testHelloTreeClickAndErrorsOverWebSocket() async throws {
        let ui = FakeUI()
        let (server, dir) = try start(ui)
        defer {
            server.stop()
            try? FileManager.default.removeItem(at: dir)
        }
        let ws = socket(server.port())
        defer { ws.cancel(with: .goingAway, reason: nil) }
        let hello = try await call(ws, 1, "hello", #"{"client":"test","proto":1}"#)
        XCTAssertEqual(hello["ok"]?.bool, true)
        XCTAssertEqual(hello["result"]?["app"]?.string, "orrery-mac")
        XCTAssertEqual(hello["result"]?["os"]?.string, "macos")
        XCTAssertEqual(hello["result"]?["version"]?.string, "9.9.9")
        XCTAssertEqual(hello["result"]?["sandbox"]?.bool, true)
        let tree = try await call(ws, 2, "tree", #"{"depth":1}"#)
        XCTAssertEqual(tree["result"]?["id"]?.string, "window")
        XCTAssertEqual(tree["result"]?["children"]?.array?.count, 5)
        let click = try await call(ws, 3, "click", #"{"id":"kit.button.save"}"#)
        XCTAssertEqual(click["result"]?["hit"]?["x"]?.number, 230)
        let dis = try await call(ws, 4, "click", #"{"id":"kit.button.off"}"#)
        XCTAssertEqual(dis["error"]?["code"]?.string, "disabled")
        let amb = try await call(ws, 5, "find", #"{"id":"rail.row.*"}"#)
        XCTAssertEqual(amb["error"]?["code"]?.string, "ambiguous")
        let unk = try await call(ws, 6, "nope")
        XCTAssertEqual(unk["error"]?["code"]?.string, "unsupported")
        let osKey = try await call(ws, 7, "key", #"{"combo":"A","os":true}"#)
        XCTAssertEqual(osKey["error"]?["code"]?.string, "forbidden")
        XCTAssertEqual(ui.log, ["click:kit.button.save:left:1:"])
    }

    func testAgentPaneInputIsRefusedByHost() async throws {
        let ui = FakeUI()
        ui.agent = true
        let (server, dir) = try start(ui)
        defer {
            server.stop()
            try? FileManager.default.removeItem(at: dir)
        }
        let ws = socket(server.port())
        defer { ws.cancel(with: .goingAway, reason: nil) }
        let r = try await call(ws, 1, "type", #"{"text":"rm -rf"}"#)
        XCTAssertEqual(r["error"]?["code"]?.string, "forbidden")
        XCTAssertTrue(ui.log.isEmpty)
    }

    func testBadTokenAndNonSandboxAreRejected() async throws {
        let (server, dir) = try start(FakeUI())
        defer {
            server.stop()
            try? FileManager.default.removeItem(at: dir)
        }
        let bad = socket(server.port(), token: "wrong-token-0123456789")
        do {
            _ = try await bad.receive()
            XCTFail("bad token must not connect")
        } catch {}
        let dir2 = FileManager.default.temporaryDirectory.appendingPathComponent("e2e-nosandbox-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir2, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir2) }
        let adapter = E2EAdapter(router: makeRouter(FakeUI()), version: "1", build: "debug")
        XCTAssertThrowsError(try e2eStart(cfg: E2eConfigDto(token: Self.token, dataDir: dir2.path, port: 0, allowOsInput: false, allowAgentInput: false), adapter: adapter))
    }

    func testServerBindsLoopbackOnly() throws {
        let (server, dir) = try start(FakeUI())
        defer {
            server.stop()
            try? FileManager.default.removeItem(at: dir)
        }
        XCTAssertGreaterThan(server.port(), 0)
        let out = try shell("/usr/sbin/lsof", ["-nP", "-iTCP:\(server.port())", "-sTCP:LISTEN"])
        XCTAssertTrue(out.contains("127.0.0.1:\(server.port())"), out)
        XCTAssertFalse(out.contains("*:\(server.port())"), out)
    }

    func shell(_ path: String, _ args: [String]) throws -> String {
        let p = Process()
        p.executableURL = URL(fileURLWithPath: path)
        p.arguments = args
        let pipe = Pipe()
        p.standardOutput = pipe
        try p.run()
        p.waitUntilExit()
        return String(decoding: pipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
    }
}
