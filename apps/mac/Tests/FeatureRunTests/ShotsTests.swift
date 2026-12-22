import AppKit
import XCTest
import OrreryBridge
@testable import FeatureRun

private final class Script: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private var log: [(String, JSONValue)] = []
    private var held: Set<String> = []
    private var parked: CheckedContinuation<Void, Never>?
    var replies: [String: JSONValue]

    init(_ replies: [String: String]) {
        self.replies = replies.mapValues { try! JSONDecoder().decode(JSONValue.self, from: Data($0.utf8)) }
    }

    var sent: [String] {
        lock.withLock {
            log.map { channel, arg in
                channel.dropFirst(4) + (arg["op"]?.string.map { ":\($0)" } ?? "")
            }
        }
    }

    var waiting: Bool { lock.withLock { parked != nil } }

    func hold(_ key: String) { lock.withLock { _ = held.insert(key) } }

    func release() {
        let next = lock.withLock {
            let c = parked
            parked = nil
            return c
        }
        next?.resume()
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        let arg = args.first ?? .null
        let key = String(channel.dropFirst(4)) + (arg["op"]?.string.map { ":\($0)" } ?? "")
        let wait = lock.withLock {
            log.append((channel, arg))
            return held.remove(key) != nil
        }
        if wait { await withCheckedContinuation { c in lock.withLock { parked = c } } }
        return .success(replies[key] ?? replies[String(channel.dropFirst(4))] ?? .object(["ok": .bool(true)]))
    }
}

private let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="
private let devices = #"[{"id":"A","name":"Pixel","platform":"android","state":"ready"},{"id":"B","name":"Tab","platform":"android","state":"ready"},{"id":"I","name":"iPhone","platform":"ios","state":"ready"},{"id":"O","name":"Off","platform":"android","state":"offline"}]"#

@MainActor
final class ShotsTests: XCTestCase {
    private var base: URL!

    override func setUpWithError() throws {
        base = FileManager.default.temporaryDirectory.appendingPathComponent("shots-\(UUID().uuidString)")
    }

    override func tearDownWithError() throws {
        try? FileManager.default.removeItem(at: base)
    }

    private func until(_ done: () -> Bool) async {
        for _ in 0..<500 where !done() { try? await Task.sleep(for: .milliseconds(10)) }
        XCTAssertTrue(done())
    }

    private func make(_ extra: [String: String] = [:], config: RunConfig? = nil) async -> (ShotsModel, Script, ChannelHub) {
        var replies = ["run-devices": devices, "dev-screencap": #"{"ok":true,"png":"\#(png)"}"#]
        replies.merge(extra) { _, b in b }
        let script = Script(replies)
        let hub = ChannelHub(channels: script)
        let m = ShotsModel(hub: hub, root: "/p", config: config, base: base)
        m.settle = .zero
        m.buildSettle = .zero
        await m.load()
        return (m, script, hub)
    }

    func testOnlyReadyAndroidDevicesAreListedAndPickedUpToTheMax() async {
        let (m, script, _) = await make()
        XCTAssertEqual(m.devices.value?.map(\.id), ["A", "B"])
        XCTAssertEqual(m.selected, ["A", "B"])
        XCTAssertEqual(script.sent, ["dev-variant:sweep", "run-devices"])
        XCTAssertNil(m.buildName)
        m.toggle("A")
        m.toggle("B")
        await m.capture()
        XCTAssertFalse(m.ready)
        XCTAssertNotNil(m.note)
    }

    func testAsIsCapturesWithoutAskingAndSavesEachImage() async {
        let (m, script, _) = await make()
        await m.capture()
        XCTAssertNil(m.ask)
        XCTAssertEqual(script.sent.suffix(2), ["dev-screencap", "dev-screencap"])
        XCTAssertTrue(m.path("A").map(FileManager.default.fileExists(atPath:)) ?? false)
        XCTAssertNotEqual(m.path("A"), m.path("B"))
        var written = 0
        m.write = { _ in written += 1; return true }
        m.copy("A")
        XCTAssertEqual(written, 1)
    }

    func testAVariantAsksOnceThenAppliesShootsAndRestores() async {
        let (m, script, _) = await make()
        m.toggle("B")
        m.variant = .dark
        await m.capture()
        XCTAssertEqual(m.ask, .capture(["A"]))
        XCTAssertFalse(script.sent.contains("dev-variant:apply"))
        await m.confirm()
        XCTAssertEqual(script.sent.suffix(3), ["dev-variant:apply", "dev-screencap", "dev-variant:restore"])
        XCTAssertTrue(m.stuck.isEmpty)
        XCTAssertFalse(m.running)
    }

    func testFailedApplyRestoresOnlyWhenSomethingMayHaveChanged() async {
        let (m, script, _) = await make(["dev-variant:apply": #"{"ok":false,"error":"read-failed"}"#])
        m.toggle("B")
        m.variant = .light
        await m.capture()
        await m.confirm()
        XCTAssertFalse(script.sent.contains("dev-variant:restore"))
        XCTAssertFalse(script.sent.contains("dev-screencap"))
        let (other, log, _) = await make(["dev-variant:apply": #"{"ok":false,"error":"apply-failed"}"#, "dev-variant:restore": #"{"ok":false}"#])
        other.toggle("B")
        other.variant = .font
        await other.capture()
        await other.confirm()
        XCTAssertEqual(log.sent.last, "dev-variant:restore")
        XCTAssertEqual(other.stuck, ["A"])
    }

    func testClosingWhileApplyIsInFlightRestoresAndTakesNoPicture() async {
        let (m, script, _) = await make()
        script.hold("dev-variant:apply")
        m.variant = .dark
        await m.capture()
        let work = Task { await m.confirm() }
        await until { script.waiting }
        m.close()
        script.release()
        await work.value
        XCTAssertEqual(script.sent.last, "dev-variant:restore")
        XCTAssertFalse(script.sent.contains("dev-screencap"))
        XCTAssertEqual(script.sent.filter { $0 == "dev-variant:apply" }.count, 1)
    }

    private let config = RunConfig(id: "c1", name: "app", type: "android")

    private func event(_ state: String, apk: Bool) -> ChannelEvent {
        var session: [String: JSONValue] = ["id": .string("s1"), "state": .string(state)]
        if apk { session["apk"] = .object(["path": .string("/o/app.apk"), "applicationId": .string("com.ex")]) }
        return ChannelEvent(name: "ccm:run-event", payload: .object(["type": .string("session"), "session": .object(session)]))
    }

    func testBuildInstallsOpensThenCaptures() async {
        let (m, script, hub) = await make(["run-start": #"{"ok":true,"sessionId":"s1"}"#], config: config)
        m.toggle("B")
        m.askBuild()
        XCTAssertEqual(m.ask, .build(["A"]))
        XCTAssertFalse(script.sent.contains("run-start"))
        let work = Task { await m.confirm() }
        await until { script.sent.contains("run-start") }
        hub.emit(event("stopped", apk: true))
        await work.value
        XCTAssertEqual(script.sent.suffix(4), ["run-start", "dev-install", "dev-open-app", "dev-screencap"])
        XCTAssertNotNil(m.path("A"))
    }

    func testFailedBuildInstallsNothingAndAFailedInstallIsNotCaptured() async {
        let (m, script, hub) = await make(["run-start": #"{"ok":true,"sessionId":"s1"}"#], config: config)
        m.askBuild()
        let work = Task { await m.confirm() }
        await until { script.sent.contains("run-start") }
        hub.emit(event("failed", apk: false))
        await work.value
        XCTAssertFalse(script.sent.contains("dev-install"))
        XCTAssertNotNil(m.note)

        let (other, log, hub2) = await make(["run-start": #"{"ok":true,"sessionId":"s1"}"#, "dev-install": #"{"ok":false,"error":"signature"}"#], config: config)
        other.askBuild()
        let again = Task { await other.confirm() }
        await until { log.sent.contains("run-start") }
        hub2.emit(event("stopped", apk: true))
        await again.value
        XCTAssertFalse(log.sent.contains("dev-open-app"))
        XCTAssertFalse(log.sent.contains("dev-screencap"))
        guard case .failed = other.shots["A"] else { return XCTFail() }
    }

    func testClosingDuringABuildStopsItAndInstallsNothing() async {
        let (m, script, _) = await make(["run-start": #"{"ok":true,"sessionId":"s1"}"#], config: config)
        m.askBuild()
        let work = Task { await m.confirm() }
        await until { script.sent.contains("run-start") }
        try? await Task.sleep(for: .milliseconds(50))
        m.close()
        await work.value
        await until { script.sent.contains("run-stop") }
        XCTAssertFalse(script.sent.contains("dev-install"))
    }
}
