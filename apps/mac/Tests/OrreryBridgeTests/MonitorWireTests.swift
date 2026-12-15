import XCTest
@testable import OrreryBridge

final class MonitorWireTests: XCTestCase {
    func fixture() throws -> Data {
        let url = try XCTUnwrap(Bundle.module.url(forResource: "dev-core-snapshot", withExtension: "json", subdirectory: "Fixtures"))
        return try Data(contentsOf: url)
    }

    func testParsesRealDevCoreSnapshot() throws {
        let message = try XCTUnwrap(MonitorWire.parse(try fixture()))
        XCTAssertEqual(message.seq, 7)
        guard case .snapshot(let snap, _) = message.events.first else { return XCTFail("no snapshot") }
        XCTAssertEqual(snap.terminals.count, 5)
        XCTAssertEqual(snap.agents.count, 19)
        XCTAssertTrue(snap.agents.contains { $0.role == .subagent && $0.status == .done })
        XCTAssertTrue(snap.terminals.contains { $0.status == .waiting && $0.waitingFor == "permission prompt" })
    }

    func testUnknownStatusMapsToUnknown() throws {
        let json = #"{"seq":1,"events":[{"type":"snapshot","payload":{"terminals":[{"id":"a","title":"A","status":"sleeping"}],"agents":[]}}]}"#
        let message = try XCTUnwrap(MonitorWire.parse(json))
        guard case .snapshot(let snap, _) = message.events.first else { return XCTFail() }
        XCTAssertEqual(snap.terminals.first?.status, .unknown)
    }

    func testUnknownEventsAndFieldsAreIgnored() throws {
        let json = #"{"seq":2,"events":[{"type":"office.snapshot","payload":{}},{"type":"terminal.updated","payload":{"id":"a","newField":42}}]}"#
        let message = try XCTUnwrap(MonitorWire.parse(json))
        XCTAssertEqual(message.events.count, 2)
        XCTAssertEqual(message.events.first, .ignored("office.snapshot"))
    }

    func testBadElementDoesNotDropSnapshot() throws {
        let json = #"{"seq":1,"events":[{"type":"snapshot","payload":{"terminals":[{"id":"a","title":"A","status":"idle"},{"id":7}],"agents":[]}}]}"#
        let message = try XCTUnwrap(MonitorWire.parse(json))
        guard case .snapshot(let snap, _) = message.events.first else { return XCTFail() }
        XCTAssertEqual(snap.terminals.map(\.id), ["a"])
    }

    func testGarbageReturnsNil() {
        XCTAssertNil(MonitorWire.parse("not json"))
    }

    func testFormatHelpers() {
        let now = Date(timeIntervalSince1970: 1_000_000)
        XCTAssertEqual(Format.age(SampleData.iso(125, now: now), now: now), "2m")
        XCTAssertEqual(Format.age(SampleData.iso(7300, now: now), now: now), "2h")
        XCTAssertEqual(Format.shortModel("claude-opus-5-5"), "opus")
        XCTAssertEqual(Format.shortModel("gpt-5"), "gpt-5")
        XCTAssertEqual(Format.lastPathComponent(#"D:\work\demo\android-ads"#), "android-ads")
        XCTAssertEqual(Format.lastPathComponent("/Users/x/orrery/"), "orrery")
        XCTAssertEqual(DevCoreSource.backoff(0), 1)
        XCTAssertEqual(DevCoreSource.backoff(99), 15)
    }
}
