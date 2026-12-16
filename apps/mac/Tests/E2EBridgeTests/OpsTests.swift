import Foundation
import XCTest
@testable import E2EBridge
import OrreryBridge
@preconcurrency import OrreryFFI
import Synchronization

@MainActor
final class OpsTests: XCTestCase {
    static let token = "ops-token-0123456789"

    final class Seen: @unchecked Sendable {
        let lock = Mutex<[String]>([])
        func add(_ s: String) { lock.withLock { $0.append(s) } }
        var all: [String] { lock.withLock { $0 } }
    }

    func start(hooks: E2EHostHooks) throws -> (E2eServerFfi, URL) {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("e2e-ops-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        try Data().write(to: dir.appendingPathComponent(".orrery-e2e-sandbox"))
        let adapter = E2EAdapter(router: makeRouter(FakeUI(), hooks: hooks), version: "9.9.9", build: "debug")
        let cfg = E2eConfigDto(token: Self.token, dataDir: dir.path, port: 0, allowOsInput: false, allowAgentInput: false)
        return (try e2eStart(cfg: cfg, adapter: adapter), dir)
    }

    func socket(_ port: UInt16) -> URLSessionWebSocketTask {
        var req = URLRequest(url: URL(string: "ws://127.0.0.1:\(port)/e2e")!)
        req.setValue("orrery.e2e.\(Self.token)", forHTTPHeaderField: "Sec-WebSocket-Protocol")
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

    func openLink(_ url: String) -> String {
        "{\"op\":\"open-link\",\"url\":\"" + url + "\"}"
    }

    func testOpenLinkAndSeedGoThroughTheHooks() async throws {
        let seen = Seen()
        var hooks = E2EHostHooks()
        hooks.openLink = { url throws(E2EFailure) -> JSONValue in
            seen.add("link:\(url)")
            return .obj([:])
        }
        hooks.seed = { fixture, args throws(E2EFailure) -> JSONValue in
            seen.add("seed:\(fixture):\(args["panes"]?.int ?? -1):\(args["addPane"]?.bool == true)")
            return .obj(["panes": .array([.string("t1"), .string("t2")])])
        }
        let (server, dir) = try start(hooks: hooks)
        defer {
            server.stop()
            try? FileManager.default.removeItem(at: dir)
        }
        let ws = socket(server.port())
        defer { ws.cancel(with: .goingAway, reason: nil) }
        _ = try await call(ws, 1, "hello", #"{"client":"test","proto":1}"#)
        let link = try await call(ws, 2, "app", openLink("agent-monitor://focus?k=a"))
        XCTAssertEqual(link["ok"]?.bool, true)
        let bad = try await call(ws, 3, "app", openLink("https://example.com"))
        XCTAssertEqual(bad["error"]?["code"]?.string, "bad_args")
        let seeded = try await call(ws, 4, "seed", #"{"fixture":"workspace","args":{"panes":2,"addPane":true}}"#)
        XCTAssertEqual(seeded["result"]?["panes"]?.array?.count, 2)
        XCTAssertEqual(seen.all, ["link:agent-monitor://focus?k=a", "seed:workspace:2:true"])
    }

    func testUnsupportedOpsStayUnsupported() async throws {
        let (server, dir) = try start(hooks: E2EHostHooks())
        defer {
            server.stop()
            try? FileManager.default.removeItem(at: dir)
        }
        let ws = socket(server.port())
        defer { ws.cancel(with: .goingAway, reason: nil) }
        _ = try await call(ws, 1, "hello", #"{"client":"test","proto":1}"#)
        let cases: [(String, String)] = [
            ("app", openLink("agent-monitor://focus?k=a")),
            ("app", #"{"op":"second-instance","args":[]}"#),
            ("mcp", #"{"tool":"list_sessions","args":{}}"#),
            ("seed", #"{"fixture":"workspace","args":{"waiting":true}}"#),
            ("seed", #"{"fixture":"workspace","args":{"menu":"permission"}}"#),
            ("seed", "{\"fixture\":\"telegram\",\"args\":{\"api\":\"http:" + "//127.0.0.1:9\",\"token\":\"abc\",\"pairedChatId\":1}}"),
            ("seed", #"{"fixture":"phone","args":{}}"#),
        ]
        for (i, c) in cases.enumerated() {
            let r = try await call(ws, 10 + i, c.0, c.1)
            XCTAssertEqual(r["error"]?["code"]?.string, "unsupported", "case \(i)")
        }
    }

    func testMcpInputToolsAreForbiddenWithoutAgentInput() async throws {
        let (server, dir) = try start(hooks: E2EHostHooks())
        defer {
            server.stop()
            try? FileManager.default.removeItem(at: dir)
        }
        let ws = socket(server.port())
        defer { ws.cancel(with: .goingAway, reason: nil) }
        _ = try await call(ws, 1, "hello", #"{"client":"test","proto":1}"#)
        let send = try await call(ws, 2, "mcp", #"{"tool":"send_to_session","args":{"text":"x"}}"#)
        XCTAssertEqual(send["error"]?["code"]?.string, "forbidden")
        let open = try await call(ws, 3, "mcp", #"{"tool":"open_session","args":{"submit":true}}"#)
        XCTAssertEqual(open["error"]?["code"]?.string, "forbidden")
    }
}
