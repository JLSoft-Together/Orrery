import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class DevicesModelTests: XCTestCase {
    private func make(_ replies: [String: JSONValue] = RunFixtures.replies) -> (DevicesModel, ChannelHub, FakeChannels) {
        let fake = FakeChannels(replies)
        let hub = ChannelHub(channels: fake)
        return (DevicesModel(hub: hub), hub, fake)
    }

    func testReloadMergesSnapshotAndAvds() async {
        let (m, _, _) = make()
        await m.reload()
        XCTAssertEqual(m.adbVersion, "35.0.2")
        XCTAssertEqual(m.rows.map(\.key).sorted(), ["a:192.168.1.31:5555", "v:Pixel_8_API_35", "v:Tablet_API_34"])
        XCTAssertEqual(m.rows.first { $0.key == "v:Tablet_API_34" }?.isOnline, false)
    }

    func testNotPortedDisablesActions() async {
        let (m, _, fake) = make([:])
        await m.reload()
        XCTAssertEqual(m.unavailable, .notPorted("ccm:dev-snapshot"))
        m.address = "192.168.1.5:5555"
        XCTAssertFalse(m.canPair)
        await m.pair()
        await m.startAvd("P", mode: .cold)
        XCTAssertEqual(fake.called("ccm:dev-connect"), 0)
        XCTAssertEqual(fake.called("ccm:avd-start"), 0)
    }

    func testStartCallsChannelWithMode() async {
        let (m, _, fake) = make(RunFixtures.replies.merging(["ccm:avd-start": .object(["ok": .bool(true)])]) { $1 })
        await m.reload()
        XCTAssertEqual(fake.called("ccm:avd-start"), 0)
        await m.startAvd("Tablet_API_34", mode: .cold)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:avd-start" }?.1, [.string("Tablet_API_34"), .string("cold")])
        XCTAssertNil(m.busy)
    }

    func testWipeNeedsConfirm() async {
        let (m, _, fake) = make(RunFixtures.replies.merging(["ccm:avd-start": .object(["ok": .bool(true)])]) { $1 })
        await m.reload()
        m.requestWipe("Tablet_API_34")
        XCTAssertEqual(m.pendingWipe, "Tablet_API_34")
        XCTAssertEqual(fake.called("ccm:avd-start"), 0)
        m.cancelWipe()
        await m.confirmWipe()
        XCTAssertEqual(fake.called("ccm:avd-start"), 0)
        m.requestWipe("Tablet_API_34")
        await m.confirmWipe()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:avd-start" }?.1, [.string("Tablet_API_34"), .string("wipe")])
        XCTAssertNil(m.pendingWipe)
    }

    func testPairChoosesConnectOrPair() async {
        let (m, _, fake) = make(RunFixtures.replies.merging(["ccm:dev-connect": .object(["ok": .bool(true)]), "ccm:dev-pair": .object(["ok": .bool(false), "error": .string("bad code")])]) { $1 })
        await m.reload()
        m.address = "192.168.1.5:5555"
        XCTAssertTrue(m.canPair)
        await m.pair()
        XCTAssertEqual(fake.called("ccm:dev-connect"), 1)
        m.address = "192.168.1.5:37000"
        m.code = "12345"
        XCTAssertFalse(m.canPair)
        await m.pair()
        XCTAssertEqual(fake.called("ccm:dev-pair"), 0)
        m.code = "123456"
        await m.pair()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-pair" }?.1, [.string("192.168.1.5:37000"), .string("123456")])
        XCTAssertEqual(m.note, "bad code")
    }

    func testDevEventUpdatesRowsAndSelection() async {
        let (m, hub, _) = make()
        await m.reload()
        m.toggle("a:192.168.1.31:5555")
        XCTAssertEqual(m.selectedCount, 1)
        let payload: JSONValue = .object(["type": .string("devices"), "devices": .array([])])
        hub.emit(ChannelEvent(name: "ccm:dev-event", payload: payload))
        XCTAssertEqual(m.selectedCount, 0)
        XCTAssertEqual(m.rows.map(\.key), ["v:Tablet_API_34"])
        m.toggleAll()
        XCTAssertTrue(m.allSelected)
        m.toggleAll()
        XCTAssertEqual(m.selectedCount, 0)
    }
}
