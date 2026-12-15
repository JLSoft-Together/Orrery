import XCTest
import OrreryBridge
@testable import FeatureRun

final class DevicesTests: XCTestCase {
    private func remote(_ id: String, _ name: String, state: String = "connected", model: String? = "SM-A336E", hash: String? = nil) -> RemoteDevice {
        RemoteDevice(deviceId: id, name: name, state: state, model: model, adbSerialHash: hash)
    }

    private func adb(_ id: String, _ name: String, transport: String = "usb", model: String? = "SM_A336E") -> AdbDevice {
        AdbDevice(id: id, transport: transport, model: model, name: name)
    }

    private func avd(_ serial: String?) -> AvdInfo {
        AvdInfo(name: "Medium_Phone_API_35", displayName: "Medium Phone API 35", api: 35, device: "pixel_7", serial: serial)
    }

    func testMergesSameSerialHashIgnoringCase() {
        let out = DeviceMerge.merge(MergeInput(remote: [remote("r1", "Galaxy A33", hash: "ABCDEF0123456789")], adb: [adb("R58M", "SM_A336E")], hashes: ["R58M": "abcdef0123456789"]))
        XCTAssertEqual(out.rows.count, 1)
        XCTAssertEqual(out.rows[0].link, .hash)
        XCTAssertEqual(out.rows[0].kind, .phone)
        XCTAssertTrue(out.suggestions.isEmpty)
    }

    func testSuggestsSameModelCloseNameAndKeepsTwoRows() {
        var i = MergeInput(remote: [remote("r1", "Galaxy A33")], adb: [adb("R58M", "A33 work phone")])
        var out = DeviceMerge.merge(i)
        XCTAssertEqual(out.rows.count, 2)
        XCTAssertEqual(out.suggestions.map(\.key), [MergeChoices.pairKey("r1", "R58M")])
        i.remote.append(remote("r2", "Galaxy A33 spare"))
        out = DeviceMerge.merge(i)
        XCTAssertEqual(out.suggestions.count, 1)
        XCTAssertEqual(out.rows.filter { $0.suggestion != nil }.count, 1)
    }

    func testNeverMergesByNameOrModelAlone() {
        var i = MergeInput(remote: [remote("r1", "Pixel 8", model: "Pixel 8")], adb: [adb("R58M", "Pixel 8", model: "Redmi Note 12")])
        var out = DeviceMerge.merge(i)
        XCTAssertEqual([out.rows.count, out.suggestions.count], [2, 0])
        i.remote = [remote("r1", "Kitchen tablet")]
        i.adb = [adb("R58M", "Desk unit")]
        out = DeviceMerge.merge(i)
        XCTAssertEqual([out.rows.count, out.suggestions.count], [2, 0])
    }

    func testRemembersMergeAndKeepApart() {
        var i = MergeInput(remote: [remote("r1", "Galaxy A33")], adb: [adb("R58M", "A33 work phone")])
        let k = MergeChoices.pairKey("r1", "R58M")
        i.choices = MergeChoices().choosing(k, merge: true)
        var out = DeviceMerge.merge(i)
        XCTAssertEqual(out.rows.count, 1)
        XCTAssertEqual(out.rows[0].link, .chosen)
        i.choices = MergeChoices().choosing(k, merge: false)
        out = DeviceMerge.merge(i)
        XCTAssertEqual([out.rows.count, out.suggestions.count], [2, 0])
        let both = MergeChoices().choosing(k, merge: true).choosing(k, merge: false)
        XCTAssertEqual(both, MergeChoices(merged: [], split: [k]))
        XCTAssertEqual(both.forgetting(k), MergeChoices())
    }

    func testOneAdbDeviceClaimedByOneRemoteOnly() {
        let h = { (id: String) in self.remote(id, id, hash: "aa") }
        let out = DeviceMerge.merge(MergeInput(remote: [h("r1"), h("r2")], adb: [adb("R58M", "SM_A336E")], hashes: ["R58M": "aa"]))
        XCTAssertEqual(out.rows.filter { $0.adb != nil }.count, 1)
        XCTAssertEqual(out.rows.count, 2)
    }

    func testDropsRevokedRemotes() {
        let out = DeviceMerge.merge(MergeInput(remote: [remote("x", "x", state: "revoked"), remote("y", "y")]))
        XCTAssertEqual(out.rows.compactMap { $0.remote?.deviceId }, ["y"])
    }

    func testListsOfflineAvdAndRunningEmulatorOnce() {
        var off = DeviceMerge.merge(MergeInput(avds: [avd(nil)]))
        XCTAssertEqual(off.rows.count, 1)
        XCTAssertEqual(off.rows[0].kind, .emulator)
        XCTAssertEqual(off.rows[0].name, "Medium Phone API 35")
        XCTAssertEqual(off.rows[0].model, "pixel_7, API 35")
        XCTAssertNil(off.rows[0].adb)
        off = DeviceMerge.merge(MergeInput(adb: [adb("emulator-5554", "sdk_gphone", transport: "emulator")], avds: [avd("emulator-5554")]))
        XCTAssertEqual(off.rows.count, 1)
        XCTAssertEqual(off.rows[0].key, "v:Medium_Phone_API_35")
        XCTAssertEqual(off.rows[0].kind, .emulator)
    }

    func testOnlineRowsSortFirstThenByName() {
        let st = { (id: String, name: String, state: String) in self.remote(id, name, state: state, model: nil) }
        let out = DeviceMerge.merge(MergeInput(remote: [st("z", "Zed", "connected"), st("a", "Alpha", "idle"), st("m", "Mid", "connected")]))
        XCTAssertEqual(out.rows.map(\.name), ["Mid", "Zed", "Alpha"])
    }

    func testNoSuggestionIntoEmulator() {
        let i = MergeInput(remote: [remote("r1", "sdk gphone", model: "sdk_gphone")], adb: [adb("emulator-5554", "sdk gphone", transport: "emulator", model: "sdk_gphone")])
        XCTAssertTrue(DeviceMerge.merge(i).suggestions.isEmpty)
    }

    func testSimilarityHelpers() {
        XCTAssertTrue(DeviceMerge.sameModel("Samsung SM-A336E", "SM_A336E"))
        XCTAssertFalse(DeviceMerge.sameModel("A33", "A33"))
        XCTAssertFalse(DeviceMerge.sameModel(nil, "SM_A336E"))
        XCTAssertTrue(DeviceMerge.closeNames("Galaxy A33", "A33 work phone"))
        XCTAssertTrue(DeviceMerge.closeNames("SM-A336E", "sm_a336e"))
        XCTAssertFalse(DeviceMerge.closeNames("Kitchen tablet", "Desk unit"))
    }

    func testValidatesWifiPair() {
        XCTAssertEqual(WifiPairInput.validate(address: "", code: ""), .empty)
        XCTAssertEqual(WifiPairInput.validate(address: "192.168.1.5", code: ""), .invalidAddress)
        XCTAssertEqual(WifiPairInput.validate(address: "192.168.1.5:99999", code: ""), .invalidAddress)
        XCTAssertEqual(WifiPairInput.validate(address: " 192.168.1.5:5555 ", code: ""), .connect(address: "192.168.1.5:5555"))
        XCTAssertEqual(WifiPairInput.validate(address: "192.168.1.5:37000", code: "123456"), .pair(address: "192.168.1.5:37000", code: "123456"))
        XCTAssertEqual(WifiPairInput.validate(address: "192.168.1.5:37000", code: "12345"), .invalidCode)
        XCTAssertEqual(WifiPairInput.validate(address: "192.168.1.5:37000", code: "12345a"), .invalidCode)
        XCTAssertTrue(WifiPairInput.validCode("000000"))
        XCTAssertFalse(WifiPairInput.validate(address: "x", code: "").isSubmittable)
    }

    func testParsesDevicesDTO() {
        let snap = DevicesDTO.snapshot(JSONValue.parse(#"{"adb":"35.0.2","autoConnect":true,"devices":[{"id":"a","name":"A","online":true,"transport":"usb"},3]}"#) ?? .null)
        XCTAssertEqual(snap.adb, "35.0.2")
        XCTAssertEqual(snap.devices.count, 1)
        XCTAssertTrue(snap.autoConnect)
        if case .success(let l) = DevicesDTO.avds(JSONValue.parse(#"{"ok":true,"avds":[{"name":"P","api":35,"serial":null},{"x":1}]}"#) ?? .null) { XCTAssertEqual(l.count, 1) } else { XCTFail() }
        if case .failure(let e) = DevicesDTO.avds(JSONValue.parse(#"{"ok":false,"error":"no sdk"}"#) ?? .null) { XCTAssertEqual(e, .failed("no sdk")) } else { XCTFail() }
        XCTAssertNil(DevicesDTO.event(JSONValue.parse(#"{"type":"other"}"#) ?? .null))
        XCTAssertEqual(DevicesDTO.avdStartArgs("P", .wipe), [.string("P"), .string("wipe")])
    }

    func testSelection() {
        var s = Selection()
        s.toggle("a")
        s.toggle("b")
        XCTAssertTrue(s.allSelected(total: 2))
        s.toggle("a")
        XCTAssertFalse(s.contains("a"))
        s.retain(["c"])
        XCTAssertTrue(s.keys.isEmpty)
        XCTAssertFalse(s.allSelected(total: 0))
    }
}
