import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class DevicesAliasTests: XCTestCase {
    private let phone = "192.168.1.31:5555"

    private func make(_ extra: [String: JSONValue] = [:]) -> (DevicesModel, FakeChannels) {
        var replies = RunFixtures.replies
        replies["ccm:dev-alias"] = .object(["ok": .bool(true)])
        for (k, v) in extra { replies[k] = v }
        let fake = FakeChannels(replies)
        return (DevicesModel(hub: ChannelHub(channels: fake)), fake)
    }

    func testRenameSendsTrimmedAlias() async {
        let (m, fake) = make()
        await m.reload()
        m.beginRename(phone)
        XCTAssertEqual(m.renaming, phone)
        m.renameText = "  Bench phone  "
        await m.commitRename()
        XCTAssertNil(m.renaming)
        XCTAssertEqual(fake.called("ccm:dev-alias"), 1)
        let args = fake.calls.last { $0.0 == "ccm:dev-alias" }?.1
        XCTAssertEqual(args, [.string(phone), .string("Bench phone")])
    }

    func testEmptyTextClearsAliasAndUnchangedIsSkipped() async {
        let (m, fake) = make()
        await m.reload()
        m.beginRename(phone)
        m.renameText = "x"
        await m.commitRename()
        let args = fake.calls.last { $0.0 == "ccm:dev-alias" }?.1
        XCTAssertEqual(args, [.string(phone), .string("x")])
        fake.set("ccm:dev-snapshot", .object(["adb": .string("35"), "devices": .array([.object(["id": .string(phone), "state": .string("ready"), "transport": .string("wifi"), "name": .string("x"), "alias": .string("x"), "online": .bool(true)])])]))
        await m.reload()
        m.beginRename(phone)
        XCTAssertEqual(m.renameText, "x")
        m.renameText = "   "
        await m.commitRename()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-alias" }?.1, [.string(phone), .null])
        m.beginRename(phone)
        await m.commitRename()
        XCTAssertEqual(fake.called("ccm:dev-alias"), 2)
    }

    func testCancelRename() async {
        let (m, fake) = make()
        await m.reload()
        m.beginRename(phone)
        m.renameText = "zzz"
        m.cancelRename()
        XCTAssertNil(m.renaming)
        XCTAssertEqual(m.renameText, "")
        XCTAssertEqual(fake.called("ccm:dev-alias"), 0)
    }

    func testAliasArgsMaxLength() {
        let long = String(repeating: "a", count: 90)
        let args = DevicesDTO.aliasArgs("id", long)
        XCTAssertEqual(args[1], .string(String(repeating: "a", count: DevicesDTO.maxAlias)))
    }

    func testCapabilityProbeWiresTools() async {
        let (m, _) = make([
            "ccm:dev-screencap": .object(["ok": .bool(false)]),
            "ccm:devfs-list": .object(["ok": .bool(false)]),
            "ccm:dev-built-apk": .object(["ok": .bool(false)]),
        ])
        await m.reload()
        XCTAssertEqual(m.enabledTools, [.capture, .files])
        XCTAssertTrue(m.apkSizeReady)
        XCTAssertTrue(m.caps.has(.capture))
        XCTAssertFalse(m.caps.has(.perf))
        XCTAssertTrue(m.caps.hasApkSize)
    }

    func testSelectAllFollowsFilter() async {
        let (m, _) = make()
        await m.reload()
        m.filter = .adb
        m.toggleAll()
        XCTAssertEqual(m.selectedCount, 1)
        XCTAssertTrue(m.allSelected)
        m.filter = .emulator
        XCTAssertEqual(m.selectedCount, 0)
        XCTAssertFalse(m.allSelected)
        m.toggleAll()
        XCTAssertEqual(m.selectedCount, m.shownRows.count)
        m.filter = .all
        XCTAssertFalse(m.allSelected)
    }

    func testCapabilityProbeOncePerAvailability() async {
        let (m, fake) = make()
        await m.reload()
        let first = fake.called("ccm:dev-screencap")
        XCTAssertEqual(first, 1)
        await m.reload()
        await m.run(.reconnect, phone)
        XCTAssertEqual(fake.called("ccm:dev-screencap"), first)
    }

    func testProbeIgnoresTimeoutAndUnknownErrors() {
        XCTAssertTrue(DevicesModel.answers(.success(.null)))
        XCTAssertTrue(DevicesModel.answers(.failure(.api(.invalid))))
        XCTAssertTrue(DevicesModel.answers(.failure(.api(.denied))))
        XCTAssertFalse(DevicesModel.answers(.failure(.api(.unknown))))
        XCTAssertFalse(DevicesModel.answers(.failure(.failed("timeout"))))
        XCTAssertFalse(DevicesModel.answers(.failure(.offline)))
        XCTAssertFalse(DevicesModel.answers(.failure(.notPorted("x"))))
    }
}

@MainActor
final class DevicesHoldTests: XCTestCase {
    func testListenHoldsAndUnlistenReleasesOnce() async {
        let fake = FakeChannels(RunFixtures.replies)
        let m = DevicesModel(hub: ChannelHub(channels: fake))
        m.listen()
        m.listen()
        try? await Task.sleep(nanoseconds: 50_000_000)
        XCTAssertEqual(fake.called("ccm:dev-hold"), 1)
        XCTAssertEqual(fake.calls.first { $0.0 == "ccm:dev-hold" }?.1, [.bool(true)])
        m.unlisten()
        m.unlisten()
        try? await Task.sleep(nanoseconds: 50_000_000)
        XCTAssertEqual(fake.called("ccm:dev-hold"), 2)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-hold" }?.1, [.bool(false)])
    }
}

@MainActor
final class DevicesHoldOrderTests: XCTestCase {
    func testRapidOpenCloseKeepsOrderAndEndsReleased() async {
        let fake = FakeChannels(RunFixtures.replies)
        let m = DevicesModel(hub: ChannelHub(channels: fake))
        for _ in 0..<5 {
            m.listen()
            m.unlisten()
        }
        try? await Task.sleep(nanoseconds: 100_000_000)
        let holds = fake.calls.filter { $0.0 == "ccm:dev-hold" }.map { $0.1 }
        XCTAssertEqual(holds.count, 10)
        XCTAssertEqual(holds, (0..<5).flatMap { _ in [[JSONValue.bool(true)], [JSONValue.bool(false)]] })
    }
}
