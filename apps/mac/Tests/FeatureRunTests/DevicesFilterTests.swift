import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class DevicesFilterTests: XCTestCase {
    private func make(_ replies: [String: JSONValue] = RunFixtures.replies) -> (DevicesModel, FakeChannels) {
        let fake = FakeChannels(replies)
        return (DevicesModel(hub: ChannelHub(channels: fake)), fake)
    }

    func testFilterCountsAndShown() async {
        let (m, _) = make()
        await m.reload()
        let counts = m.filterCounts
        XCTAssertEqual(counts[.all], 3)
        XCTAssertEqual(counts[.adb], 1)
        XCTAssertEqual(counts[.emulator], 2)
        XCTAssertEqual(counts[.remote], 0)
        XCTAssertFalse(DevicesFilter.visible(counts).contains(.remote))
        m.filter = .emulator
        XCTAssertEqual(m.shownRows.count, 2)
        m.filter = .adb
        XCTAssertEqual(m.shownRows.map(\.key), ["a:192.168.1.31:5555"])
    }

    func testCapabilitiesHideWhenMissing() async {
        let (m, _) = make([:])
        await m.reload()
        XCTAssertFalse(m.caps.hasDevices)
        XCTAssertFalse(m.caps.has(.capture))
        let (ok, _) = make()
        await ok.reload()
        XCTAssertTrue(ok.caps.hasDevices)
        XCTAssertFalse(ok.caps.hasDeviceCapture)
        XCTAssertFalse(ok.caps.hasApkSize)
        ok.enabledTools = [.capture]
        ok.apkSizeReady = true
        XCTAssertTrue(ok.caps.hasDeviceCapture)
        XCTAssertTrue(ok.caps.has(.capture))
        XCTAssertFalse(ok.caps.has(.perf))
        XCTAssertTrue(ok.caps.hasApkSize)
    }

    func testForgetCallsCoreRemove() async {
        let offline: JSONValue = .object(["adb": .string("35"), "devices": .array([.object(["id": .string("192.168.1.31:5555"), "state": .string("offline"), "transport": .string("wifi"), "name": .string("Pixel"), "online": .bool(false)])])])
        let (m, fake) = make(["ccm:dev-snapshot": offline, "ccm:avd-list": .object(["ok": .bool(true), "avds": .array([])]), "ccm:dev-remove": .array([])])
        await m.reload()
        await m.run(.forget, "192.168.1.31:5555")
        XCTAssertEqual(fake.called("ccm:dev-remove"), 1)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-remove" }?.1, DevicesDTO.idsArgs(["192.168.1.31:5555"]))
    }

    func testForgetIgnoredWhenUnavailable() async {
        let (m, fake) = make([:])
        await m.reload()
        await m.run(.forget, "x")
        XCTAssertEqual(fake.called("ccm:dev-remove"), 0)
    }
}
