import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class RunModelTests: XCTestCase {
    private func make(_ replies: [String: JSONValue] = RunFixtures.replies) -> (RunModel, ChannelHub, FakeChannels) {
        let fake = FakeChannels(replies)
        let hub = ChannelHub(channels: fake)
        return (RunModel(hub: hub), hub, fake)
    }

    private func sessionEvent(_ state: String, type: String = "flutter") -> ChannelEvent {
        ChannelEvent(name: "ccm:run-event", payload: .object(["type": .string("session"), "session": .object(["id": .string("s1"), "type": .string(type), "state": .string(state), "startedAt": .number(1)])]))
    }

    func testPushedRunEventReachesModelThroughBridge() async {
        let (m, hub, _) = make()
        m.listen()
        let bridge = ChannelEventBridge { hub.emit($0) }
        bridge.onEvent(name: ChannelEventBridge.runEvent, payloadJson: #"{"type":"devices","devices":[{"id":"d1","name":"Pixel","platform":"android","emulator":true,"state":"ready"}]}"#)
        let deadline = Date().addingTimeInterval(5)
        while m.devices.value == nil && Date() < deadline { try? await Task.sleep(for: .milliseconds(20)) }
        XCTAssertEqual(m.devices.value?.first?.id, "d1")
        XCTAssertTrue(ChannelEventBridge.forwarded.contains(ChannelEventBridge.runEvent))
    }

    func testNoCwdLoadsNothing() async {
        let (m, _, fake) = make()
        await m.refresh()
        XCTAssertEqual(fake.calls.count, 0)
        XCTAssertFalse(m.canRun)
    }

    func testNotPortedGivesDisabledState() async {
        let (m, _, fake) = make([:])
        m.cwd = "/r"
        await m.loading?.value
        XCTAssertEqual(m.unavailable, .notPorted("ccm:run-detect"))
        XCTAssertFalse(m.available)
        XCTAssertFalse(m.canRun)
        await m.run()
        await m.stopRun()
        XCTAssertEqual(fake.called("ccm:run-start"), 0)
        XCTAssertEqual(fake.called("ccm:run-stop"), 0)
    }

    func testOfflineGivesDisabledState() async {
        let hub = ChannelHub(channels: OfflineChannels())
        let m = RunModel(hub: hub)
        m.cwd = "/r"
        await m.loading?.value
        XCTAssertEqual(m.unavailable, .offline)
        XCTAssertFalse(m.canRun)
    }

    func testLoadsAndPicksFirstConfigAndDevice() async {
        let (m, _, fake) = make()
        m.cwd = "/Users/demo/work/app"
        await m.loading?.value
        XCTAssertTrue(m.available)
        XCTAssertEqual(m.configId, "debug")
        XCTAssertEqual(m.deviceId, "emulator-5554")
        XCTAssertEqual(m.detect.value??.projects.first?.name, "app")
        XCTAssertTrue(m.canRun)
        XCTAssertEqual(fake.called("ccm:run-start"), 0)
    }

    func testRunCallsChannelOnlyWhenActionCalled() async {
        let (m, _, fake) = make(RunFixtures.replies.merging(["ccm:run-start": .object(["ok": .bool(true), "sessionId": .string("s1")])]) { $1 })
        m.cwd = "/r"
        await m.loading?.value
        XCTAssertEqual(fake.called("ccm:run-start"), 0)
        await m.run()
        XCTAssertEqual(fake.called("ccm:run-start"), 1)
        let args = fake.calls.last { $0.0 == "ccm:run-start" }?.1
        XCTAssertEqual(args, RunDTO.startArgs(root: "/r", configId: "debug", deviceId: "emulator-5554"))
        XCTAssertNil(m.errorMessage)
    }

    func testRunFailureSurfacesError() async {
        let (m, _, _) = make(RunFixtures.replies.merging(["ccm:run-start": .object(["ok": .bool(false), "error": .object(["code": .string("busy"), "detail": .string("port")])])]) { $1 })
        m.cwd = "/r"
        await m.loading?.value
        await m.run()
        XCTAssertEqual(m.errorMessage, "busy: port")
    }

    func testStopAndReloadNeedLiveSession() async {
        let (m, hub, fake) = make()
        m.cwd = "/r"
        await m.loading?.value
        await m.stopRun()
        await m.reload(full: false)
        XCTAssertEqual(fake.called("ccm:run-stop"), 0)
        hub.emit(sessionEvent("running"))
        XCTAssertEqual(m.liveId, "s1")
        XCTAssertTrue(m.canReload)
        XCTAssertFalse(m.canRun)
        await m.reload(full: true)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:run-reload" }?.1, [.string("s1"), .bool(true)])
        await m.stopRun()
        XCTAssertEqual(fake.called("ccm:run-stop"), 1)
    }

    func testEventsFillLogAndGroupCrashes() async {
        let (m, hub, _) = make()
        m.cwd = "/r"
        await m.loading?.value
        hub.emit(sessionEvent("building", type: "android"))
        XCTAssertEqual(m.progress ?? 0, 1.0 / 3.0, accuracy: 0.001)
        let lines: [JSONValue] = [
            .object(["stream": .string("logcat"), "text": .string("FATAL EXCEPTION: main"), "tag": .string("AndroidRuntime"), "level": .string("E")]),
            .object(["stream": .string("logcat"), "text": .string("java.lang.IllegalStateException: boom"), "tag": .string("AndroidRuntime"), "level": .string("E")]),
            .object(["stream": .string("logcat"), "text": .string("\tat com.x.A.b(A.kt:3)"), "tag": .string("AndroidRuntime"), "level": .string("E")]),
        ]
        hub.emit(ChannelEvent(name: "ccm:run-event", payload: .object(["type": .string("log"), "sessionId": .string("s1"), "lines": .array(lines)])))
        XCTAssertEqual(m.logRows.count, 3)
        XCTAssertEqual(m.crashes.count, 1)
        XCTAssertEqual(m.crashes[0].exception, "java.lang.IllegalStateException")
        XCTAssertTrue(m.crashPrompt(m.crashes[0]).contains("java.lang.IllegalStateException boom"))
        hub.emit(ChannelEvent(name: "ccm:run-event", payload: .object(["type": .string("log"), "sessionId": .string("other"), "lines": .array(lines)])))
        XCTAssertEqual(m.logRows.count, 3)
        m.clearLog()
        XCTAssertTrue(m.logRows.isEmpty)
        XCTAssertTrue(m.crashes.isEmpty)
    }

    func testLogRowsCapAtFiveThousand() async {
        let (m, _, _) = make()
        m.push((0..<5600).map { RunLogLine(text: "l\($0)") })
        XCTAssertEqual(m.logRows.count, 5000)
        XCTAssertEqual(m.logRows.first?.text, "l600")
        XCTAssertEqual(m.logRows.first?.id, 600)
    }

    func testHistoryLoadsOnTab() async {
        let (m, _, fake) = make()
        m.cwd = "/r"
        await m.loading?.value
        XCTAssertEqual(fake.called("ccm:run-history-list"), 0)
        m.tab = .history
        await m.loading?.value
        XCTAssertEqual(m.history.value?.count, 2)
        XCTAssertEqual(m.history.value?[1].pinned, true)
    }
}
