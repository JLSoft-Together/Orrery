import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class ProblemScanTests: XCTestCase {
    private func model() -> RunModel {
        let m = RunModel(hub: ChannelHub(channels: FakeChannels([:])))
        m.scanDelay = .zero
        return m
    }

    private func session(_ id: String, type: String = "custom", state: String = "running", startedAt: Int = 1, ended: Bool = false) -> ChannelEvent {
        let end = ended ? #","endedAt":9"# : ""
        return ChannelEvent(name: "ccm:run-event", payload: m5JSON(#"{"type":"session","session":{"id":"\#(id)","configId":"c","configName":"web","type":"\#(type)","cwd":"/w/app","state":"\#(state)","startedAt":\#(startedAt)\#(end)}}"#))
    }

    private func log(_ id: String, _ text: String) -> ChannelEvent {
        ChannelEvent(name: "ccm:run-event", payload: .object(["type": .string("log"), "sessionId": .string(id), "lines": .array([.object(["text": .string(text)])])]))
    }

    private let line = "src/a.ts(3,7): error TS1005: ';' expected."

    func testCustomRunOutputBecomesProblems() async {
        let m = model()
        m.handle(session("s"))
        m.handle(log("s", line))
        m.handle(log("s", "/usr/lib/x.ts(1,1): error TS1: outside"))
        await m.finishScans()
        XCTAssertEqual(m.problems.items(under: "/w/app").map { "\($0.file):\($0.line):\($0.col)" }, ["/w/app/src/a.ts:3:7"])
    }

    func testAndroidAndFlutterRunsAreNotScanned() async {
        for type in ["android", "flutter"] {
            let m = model()
            m.handle(session("s", type: type))
            m.handle(log("s", line))
            await m.finishScans()
            XCTAssertTrue(m.problems.items(under: "/w/app").isEmpty, type)
        }
    }

    func testMessagesAreMasked() async {
        let m = model()
        m.mask = { $0.replacingOccurrences(of: "hunter2", with: "****") }
        m.handle(session("s"))
        m.handle(log("s", "src/a.ts(3,7): error TS1: bad hunter2"))
        await m.finishScans()
        XCTAssertEqual(m.problems.items(under: "/w/app").map(\.message), ["TS1: bad ****"])
    }

    func testLateScanAfterClearingIsDropped() {
        var p = RunProblems()
        p.apply(.session(RunSession(id: "s", configId: "c", type: "custom", cwd: "/w/app", startedAt: 1)))
        p.apply(.log(sessionId: "s", lines: [RunLogLine(text: line)]))
        guard let input = p.scanInput("s") else { return XCTFail("input") }
        p.clear(under: "/w/app")
        p.setScanned("s", [BuildProblem(file: "/w/app/a", line: 1, col: 1, message: "old", severity: "error")], input: input)
        XCTAssertTrue(p.items(under: "/w/app").isEmpty)
        XCTAssertNil(p.scanInput("s"))
    }

    func testLinesAfterTheEndAreAddedNotReplaced() {
        var p = RunProblems()
        p.apply(.session(RunSession(id: "s", configId: "c", type: "custom", cwd: "/w/app", startedAt: 1)))
        p.apply(.log(sessionId: "s", lines: [RunLogLine(text: "one")]))
        XCTAssertEqual(p.apply(.session(RunSession(id: "s", configId: "c", type: "custom", cwd: "/w/app", state: "failed", startedAt: 1, endedAt: 2))), "s")
        guard let first = p.scanInput("s") else { return XCTFail("first") }
        XCTAssertFalse(first.merge)
        p.setScanned("s", [BuildProblem(file: "/w/app/a", line: 1, col: 1, message: "a", severity: "error")], input: first)
        p.apply(.log(sessionId: "s", lines: [RunLogLine(text: "two")]))
        guard let second = p.scanInput("s") else { return XCTFail("second") }
        XCTAssertTrue(second.merge)
        p.setScanned("s", [BuildProblem(file: "/w/app/b", line: 2, col: 1, message: "b", severity: "warning")], input: second)
        XCTAssertEqual(p.items(under: "/w/app").map(\.message), ["a", "b"])
        p.apply(.session(RunSession(id: "s2", configId: "c", type: "custom", cwd: "/w/app", startedAt: 5)))
        XCTAssertTrue(p.items(under: "/w/app").isEmpty)
    }
}
