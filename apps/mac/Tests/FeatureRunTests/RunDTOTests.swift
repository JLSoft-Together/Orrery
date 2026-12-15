import XCTest
import OrreryBridge
@testable import FeatureRun

final class RunDTOTests: XCTestCase {
    private func j(_ s: String) -> JSONValue { JSONValue.parse(s) ?? .null }

    func testParsesEventsByTypeAndIgnoresUnknown() {
        let s = RunDTO.parseEvent(j(#"{"type":"session","session":{"id":"s1","configId":"c","type":"android","state":"building","startedAt":5,"failure":{"code":"x"},"future":1}}"#))
        guard case .session(let sess)? = s else { return XCTFail() }
        XCTAssertEqual([sess.id, sess.type, sess.failure?.code ?? ""], ["s1", "android", "x"])
        XCTAssertEqual(sess.startedAt, 5)
        let l = RunDTO.parseEvent(j(#"{"type":"log","sessionId":"s1","lines":[{"stream":"logcat","text":"hi","level":"E","tag":"T","at":1},3]}"#))
        guard case .log(_, let lines)? = l else { return XCTFail() }
        XCTAssertEqual(lines.count, 1)
        XCTAssertEqual(lines[0].tag, "T")
        XCTAssertTrue(lines[0].isError)
        guard case .devices(let d)? = RunDTO.parseEvent(j(#"{"type":"devices","devices":[{"id":"d","emulator":true}]}"#)) else { return XCTFail() }
        XCTAssertTrue(d[0].emulator)
        guard case .configs(let root, let cs)? = RunDTO.parseEvent(j(#"{"type":"configs","root":"/r","configs":[{"id":"c","type":"flutter"}]}"#)) else { return XCTFail() }
        XCTAssertEqual([root, cs[0].type], ["/r", "flutter"])
        guard case .error(_, let e)? = RunDTO.parseEvent(j(#"{"type":"error","sessionId":"s","error":{"file":"a.kt","line":3,"col":4,"message":"m","severity":"error"}}"#)) else { return XCTFail() }
        XCTAssertEqual(e.line, 3)
        XCTAssertNil(RunDTO.parseEvent(j(#"{"type":"nope"}"#)))
        XCTAssertNil(RunDTO.parseEvent(.null))
        XCTAssertNil(RunDTO.parseEvent(j(#"{"type":"session"}"#)))
    }

    func testParsesDetectConfigsDevicesHistory() {
        let d = RunDTO.parseDetect(j(#"{"root":"/r","at":9,"projects":[{"kind":"android","dir":"/r","name":"app"},{"kind":"flutter","dir":"/f","name":"f","needsPubGet":true,"platforms":["android"]}]}"#))
        XCTAssertEqual(d?.projects.count, 2)
        XCTAssertEqual(d?.projects[1].needsPubGet, true)
        XCTAssertEqual(d?.summary, "app (android), f (flutter)")
        XCTAssertNil(RunDTO.parseDetect(.null))
        XCTAssertEqual(RunDTO.parseConfigs(j(#"[{"id":"a","type":"custom"}]"#)).first?.id, "a")
        XCTAssertTrue(RunDTO.parseConfigs(j(#""junk""#)).isEmpty)
        XCTAssertEqual(RunDTO.parseDevices(j(#"[{"id":"R5","state":"ready"}]"#))[0].state, "ready")
        let h = RunDTO.parseHistory(j(#"[{"id":"h","start":1,"exitCode":1,"pinned":true,"interrupted":true,"lines":410}]"#))
        XCTAssertEqual(h[0].exitCode, 1)
        XCTAssertTrue(h[0].pinned)
        XCTAssertFalse(h[0].succeeded)
        XCTAssertEqual(RunDTO.parseHistory(j(#"[{"id":"h","start":1}]"#))[0].exitCode, nil)
    }

    func testParsesRunResult() {
        XCTAssertEqual(try? RunDTO.parseResult(j(#"{"ok":true,"sessionId":"s"}"#)).get(), "s")
        XCTAssertEqual(RunDTO.parseResult(j(#"{"ok":false,"error":{"code":"busy","detail":"d"}}"#)), .failure(EnvIssue(code: "busy", detail: "d")))
        if case .failure(let e) = RunDTO.parseResult(.null) { XCTAssertEqual(e.code, "failed") } else { XCTFail() }
        XCTAssertEqual(EnvIssue(code: "busy", detail: "d").message, "busy: d")
    }

    func testMapsStatesToPhasesAndSteps() {
        XCTAssertEqual(RunState.beforeLaunch.phase, .building)
        XCTAssertEqual(RunState.launching.phase, .installing)
        XCTAssertEqual(RunState.reloading.phase, .running)
        XCTAssertEqual(RunState.cancelled.phase, .stopped)
        XCTAssertEqual(RunState.failed.phase, .failed)
        XCTAssertTrue(RunState.stopping.isLive)
        XCTAssertFalse(RunState.stopped.isLive)
        XCTAssertNil(RunState(rawValue: "zzz"))
        XCTAssertEqual(RunState(rawValue: "before-launch"), .beforeLaunch)
        XCTAssertEqual(RunDTO.step(type: "android", state: .installing)?.0, 2)
        XCTAssertNil(RunDTO.step(type: "flutter", state: .building))
        XCTAssertNil(RunDTO.step(type: "android", state: .running))
    }

    func testBuildsArgs() {
        XCTAssertEqual(RunDTO.startArgs(root: "/r", configId: "c1", deviceId: "e"), [.object(["root": .string("/r"), "configId": .string("c1"), "deviceId": .string("e")])])
        XCTAssertEqual(RunDTO.startArgs(root: "/r", configId: "c1", deviceId: nil), [.object(["root": .string("/r"), "configId": .string("c1"), "deviceId": .null])])
        XCTAssertEqual(RunDTO.stopArgs(sessionId: "s"), [.string("s")])
        XCTAssertEqual(RunDTO.reloadArgs(sessionId: "s", full: true), [.string("s"), .bool(true)])
    }
}
