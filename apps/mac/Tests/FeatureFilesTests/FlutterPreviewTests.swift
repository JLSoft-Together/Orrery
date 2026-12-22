import XCTest
import Synchronization
import OrreryBridge
@testable import FeatureFiles

private final class FlutterFake: Channels, @unchecked Sendable {
    private struct State {
        var replies: [String: JSONValue] = [:]
        var held: Set<String> = []
        var waiting: [String: CheckedContinuation<JSONValue, Never>] = [:]
        var log: [String] = []
    }

    private let state = Mutex(State())

    func set(_ channel: String, _ v: JSONValue) { state.withLock { $0.replies[channel] = v } }
    func hold(_ channel: String) { state.withLock { _ = $0.held.insert(channel) } }
    func isHolding(_ channel: String) -> Bool { state.withLock { $0.waiting[channel] != nil } }
    var log: [String] { state.withLock { $0.log } }

    func release(_ channel: String, _ v: JSONValue) {
        state.withLock { $0.waiting.removeValue(forKey: channel) }?.resume(returning: v)
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        let v: JSONValue = await withCheckedContinuation { c in
            let now = state.withLock { s -> JSONValue? in
                s.log.append(channel)
                if s.held.contains(channel) {
                    s.waiting[channel] = c
                    return nil
                }
                return s.replies[channel] ?? .null
            }
            if let now { c.resume(returning: now) }
        }
        return .success(v)
    }
}

private func obj(_ v: [String: JSONValue]) -> JSONValue { .object(v) }

private func entry(_ id: String, _ file: String) -> JSONValue {
    obj(["id": .string(id), "file": .string(file), "line": .number(3), "symbol": .string(id), "label": .string("")])
}

@MainActor
private func until(_ what: String = "condition", file: StaticString = #filePath, line: UInt = #line, _ ok: () -> Bool) async {
    for _ in 0..<1000 where !ok() { try? await Task.sleep(for: .milliseconds(5)) }
    XCTAssertTrue(ok(), what, file: file, line: line)
}

@MainActor
final class FlutterPreviewTests: XCTestCase {
    private func rig() async -> (FlutterFake, ChannelHub, FlutterPreviewModel) {
        let fake = FlutterFake()
        fake.set("ccm:fwp-scan", obj(["flutter": .bool(true), "root": .string("/tmp/demo"), "entries": .array([entry("a", "lib/a.dart"), entry("b", "lib/b.dart")])]))
        fake.set("ccm:run-devices", .array([obj(["id": .string("emulator-5554"), "name": .string("Pixel"), "state": .string("ready")])]))
        fake.set("ccm:fwp-start", obj(["ok": .bool(true)]))
        let hub = ChannelHub(channels: fake)
        let model = FlutterPreviewModel(hub: hub)
        await model.load("/tmp/demo/lib/a.dart")
        return (fake, hub, model)
    }

    func testScanListsTheOpenFileFirstAndStartsNothing() async {
        let (fake, _, model) = await rig()
        XCTAssertEqual(model.phase, .ready)
        XCTAssertEqual(model.deviceId, "emulator-5554")
        XCTAssertEqual(model.ordered("/tmp/demo/lib/b.dart").map(\.id), ["b", "a"])
        XCTAssertFalse(fake.log.contains("ccm:fwp-start"))
        model.close()
    }

    func testRescanWhileStartingKeepsTheRunAndUsesTheScannedRoot() async {
        let (fake, _, model) = await rig()
        fake.hold("ccm:fwp-start")
        let job = Task { await model.start() }
        await until("held") { fake.isHolding("ccm:fwp-start") }
        await model.load("/tmp/demo/lib/b.dart")
        fake.release("ccm:fwp-start", obj(["ok": .bool(false), "error": obj(["code": .string("spawn")])]))
        await job.value
        XCTAssertEqual(model.projectRoot, "/tmp/demo")
        XCTAssertEqual(model.errorCode, "spawn")
        model.close()
    }

    func testStartFailureShowsTheCode() async {
        let (fake, _, model) = await rig()
        fake.set("ccm:fwp-start", obj(["ok": .bool(false), "error": obj(["code": .string("flutter-missing")])]))
        await model.start()
        XCTAssertEqual(model.state, "failed")
        XCTAssertEqual(model.errorCode, "flutter-missing")
    }

    func testStateEventsForOtherProjectsAreIgnoredAndCloseStops() async {
        let (fake, hub, model) = await rig()
        await model.start()
        hub.emit(ChannelEvent(name: ChannelEventBridge.flutterEvent, payload: obj(["root": .string("/tmp/other"), "state": .string("failed")])))
        XCTAssertEqual(model.state, "starting")
        hub.emit(ChannelEvent(name: ChannelEventBridge.flutterEvent, payload: obj(["root": .string("/tmp/demo"), "state": .string("ready"), "current": .string("a")])))
        XCTAssertEqual(model.current, "a")
        XCTAssertTrue(model.isLive)
        model.close()
        await until("stopped") { fake.log.contains("ccm:fwp-stop") }
        XCTAssertFalse(model.isLive)
    }

    func testClosingDuringStartStopsWhenTheLateReplyArrives() async {
        let (fake, _, model) = await rig()
        fake.hold("ccm:fwp-start")
        let job = Task { await model.start() }
        await until("held") { fake.isHolding("ccm:fwp-start") }
        model.close()
        fake.release("ccm:fwp-start", obj(["ok": .bool(true)]))
        await job.value
        XCTAssertEqual(fake.log.last, "ccm:fwp-stop")
        XCTAssertFalse(model.isLive)
    }

    func testClosingWithoutStartingNeverStopsSomeoneElsesRun() async {
        let (fake, _, model) = await rig()
        model.close()
        await Task.yield()
        XCTAssertFalse(fake.log.contains("ccm:fwp-stop"))
    }
}
