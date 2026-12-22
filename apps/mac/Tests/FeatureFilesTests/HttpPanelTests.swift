import XCTest
import OrreryBridge
@testable import FeatureFiles

private final class FileChannels: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private var files: [String: String]
    private var sent: [(String, [JSONValue])] = []
    var reply: JSONValue = .null
    var holdSend = false
    private var held: CheckedContinuation<Result<JSONValue, ChannelError>, Never>?
    let arrived: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation

    init(_ files: [String: String]) {
        self.files = files
        (arrived, signal) = AsyncStream.makeStream()
    }

    var calls: [(String, [JSONValue])] { lock.withLock { sent } }

    func release(_ value: JSONValue) {
        lock.withLock { held }?.resume(returning: .success(value))
    }

    func waitForCall() async {
        var it = arrived.makeAsyncIterator()
        _ = await it.next()
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        lock.withLock { sent.append((channel, args)) }
        if channel == "ccm:read-file" {
            guard let text = files[args.first?.string ?? ""] else { return .success(.object(["kind": .string("missing")])) }
            return .success(.object(["kind": .string("text"), "text": .string(text)]))
        }
        if channel == "ccm:http-send", holdSend {
            return await withCheckedContinuation { c in
                lock.withLock { held = c }
                signal.yield()
            }
        }
        return .success(reply)
    }
}

@MainActor
final class HttpPanelTests: XCTestCase {
    private let text = "### one\nGET {{host}}/a\nAuthorization: Bearer {{tok}}\n\n### two\nGET http://b\n"

    private func make(_ channels: FileChannels) -> HttpPanelModel {
        let defaults = UserDefaults(suiteName: "http-\(UUID().uuidString)")!
        return HttpPanelModel(hub: ChannelHub(channels: channels), defaults: defaults)
    }

    private func makeOpen(_ channels: FileChannels) async -> HttpPanelModel {
        let m = make(channels)
        await m.toggle()
        return m
    }

    func testClosedPanelNeverReadsEnvFiles() async {
        let ch = FileChannels(envFiles)
        let m = make(ch)
        await m.show("/w/api/a.http")
        XCTAssertTrue(ch.calls.isEmpty)
        await m.toggle()
        XCTAssertEqual(m.envs, ["dev", "prod"])
        XCTAssertFalse(ch.calls.isEmpty)
    }

    private var envFiles: [String: String] {
        ["/w/http-client.env.json": #"{"dev":{"host":"http://h"},"prod":{"host":"http://p"}}"#, "/w/http-client.private.env.json": #"{"dev":{"tok":"s3cret"}}"#]
    }

    func testEnvWalksUpAndIsRemembered() async {
        let ch = FileChannels(envFiles)
        let m = await makeOpen(ch)
        await m.show("/w/api/a.http")
        XCTAssertEqual(m.envs, ["dev", "prod"])
        XCTAssertEqual(m.env, "dev")
        m.pick("prod")
        await m.show("/w/api/b.http")
        XCTAssertEqual(m.env, "prod")
    }

    func testMissingVariablesBlockTheSendAndSecretsAreMasked() async {
        let ch = FileChannels(envFiles)
        ch.reply = .object([
            "ok": .bool(true), "status": .number(404), "statusText": .string("Not Found"), "body": .string(#"{"a":1}"#), "size": .number(7), "timeMs": .number(3),
            "headers": .array([.array([.string("Content-Type"), .string("application/json")]), .array([.string("Set-Cookie"), .string("s=1")])]),
        ])
        let m = await makeOpen(ch)
        await m.show("/w/a.http")
        await m.parse(text)
        XCTAssertEqual(m.items.map(\.label), ["one", "two"])
        m.pick("prod")
        await m.send(0, text: text)
        XCTAssertEqual(m.missing, ["tok"])
        XCTAssertFalse(ch.calls.contains { $0.0 == "ccm:http-send" })
        m.pick("dev")
        await m.send(0, text: text)
        guard case .reply(let r)? = m.outcome else { return XCTFail("no reply") }
        XCTAssertEqual(r.tone, "warning")
        XCTAssertEqual(r.headers.map(\.1), ["application/json", HttpPanelModel.masked])
        XCTAssertTrue(r.body.contains("\"a\": 1"))
        XCTAssertNil(m.sending)
        let args = ch.calls.last { $0.0 == "ccm:http-send" }?.1.first
        XCTAssertEqual(args?["url"]?.string, "http://h/a")
    }

    func testErrorsMapAndLateRepliesAreDroppedAfterTheFileChanges() async {
        let ch = FileChannels([:])
        ch.reply = .object(["ok": .bool(false), "error": .string("declined")])
        let m = await makeOpen(ch)
        await m.show("/w/a.http")
        await m.send(1, text: text)
        XCTAssertEqual(m.outcome, .failed("files.http.err.declined"))
        ch.holdSend = true
        let task = Task { await m.send(1, text: self.text) }
        await ch.waitForCall()
        XCTAssertEqual(m.sending, 1)
        await m.send(0, text: text)
        await m.show("/w/b.http")
        XCTAssertTrue(ch.calls.contains { $0.0 == "ccm:http-cancel" })
        ch.release(.object(["ok": .bool(true), "status": .number(200)]))
        await task.value
        XCTAssertNil(m.outcome)
        XCTAssertNil(m.sending)
    }

    func testOnlyHttpFilesAreSupported() {
        XCTAssertTrue(HttpPanelModel.supports("/a/x.http"))
        XCTAssertTrue(HttpPanelModel.supports("/a/x.REST"))
        XCTAssertFalse(HttpPanelModel.supports("/a/x.json"))
        XCTAssertFalse(HttpPanelModel.supports(nil))
        XCTAssertEqual(HttpPanelModel.envDirs("/a/b/c/d/e/f/g/h/i/j/x.http").count, 8)
    }
}
