import XCTest
import OrreryBridge
@testable import FeatureOrbit

final class Round7AwayTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "mac", link: .local, reach: .online)

    func inputs(_ statuses: [String: SessionStatus]) -> [OrbitMachineInput] {
        let terms = statuses.sorted { $0.key < $1.key }.map { TerminalSession(id: $0.key, title: $0.key.uppercased(), cwd: "/w", status: $0.value) }
        return [OrbitMachineInput(info: Self.local, state: MonitorState(snapshot: MonitorSnapshot(terminals: terms, agents: [])))]
    }

    func testRepeatedErrorsGroup() {
        var t = AwayTracker()
        let now = Date()
        t.observe(inputs(["a": .working, "b": .working]))
        t.leave(now: now.addingTimeInterval(-600), limit: nil)
        t.observe(inputs(["a": .error, "b": .error]))
        t.observe(inputs(["a": .working, "b": .idle]))
        t.observe(inputs(["a": .error, "b": .idle]))
        let s = t.back(now: now, inputs: inputs(["a": .error, "b": .idle]), limit: nil)
        XCTAssertEqual(s?.repeated.map(\.title), ["A"])
        XCTAssertEqual(s?.repeated.first?.count, 2)
        XCTAssertFalse(s?.failed.contains { $0.title == "A" } ?? true)
    }
}
