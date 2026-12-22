import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureRun

@MainActor
final class DevicesConnectTests: XCTestCase {
    private func json(_ t: String) -> JSONValue { JSONValue.parse(t) ?? .null }

    private func make(_ extra: [String: JSONValue] = [:]) -> (DevicesModel, ChannelHub, FakeChannels) {
        let fake = FakeChannels(RunFixtures.replies.merging(extra) { $1 })
        let hub = ChannelHub(channels: fake)
        return (DevicesModel(hub: hub), hub, fake)
    }

    private func dev(_ id: String, transport: String = "usb", state: String = "ready", online: Bool = true) -> AdbDevice {
        AdbDevice(id: id, state: state, transport: transport, online: online)
    }

    func testRowActionsMatchWeb() {
        XCTAssertEqual(RowAction.actions(for: dev("a", transport: "wifi", online: false)), [.reconnect, .forget])
        XCTAssertEqual(RowAction.actions(for: dev("a", online: false)), [.forget])
        XCTAssertEqual(RowAction.actions(for: dev("a", transport: "wifi")), [.disconnect])
        XCTAssertEqual(RowAction.actions(for: dev("a")), [.toWifi])
        XCTAssertEqual(RowAction.actions(for: dev("a", state: "unauthorized")), [])
        XCTAssertEqual(RowAction.actions(for: dev("emulator-5554", transport: "emulator")), [])
    }

    func testQrStartParsesPayloadAndFailure() {
        if case .success(let s) = DevicesDTO.qrStart(json(#"{"id":"orrery-1","payload":"WIFI:T:ADB;S:x;P:y;;"}"#)) {
            XCTAssertEqual(s, QrSession(id: "orrery-1", payload: "WIFI:T:ADB;S:x;P:y;;"))
        } else {
            XCTFail()
        }
        if case .failure(let d) = DevicesDTO.qrStart(json(#"{"ok":false,"error":"mdns-unavailable"}"#)) {
            XCTAssertEqual(d.error, "mdns-unavailable")
        } else {
            XCTFail()
        }
        XCTAssertEqual(DevicesDTO.qrEvent(json(#"{"type":"qr","id":"q","status":"pairing"}"#))?.status, .pairing)
        XCTAssertNil(DevicesDTO.qrEvent(json(#"{"type":"qr","id":"q","status":"zzz"}"#)))
        XCTAssertTrue(QrStatus.waiting.isLive)
        XCTAssertFalse(QrStatus.timeout.isLive)
    }

    func testFirstFailureSkipsCancelled() {
        let list = json(#"[{"id":"a","result":{"ok":false,"error":"cancelled"}},{"id":"b","result":{"ok":true}},{"id":"c","result":{"ok":false,"error":"connect-failed"}}]"#)
        XCTAssertEqual(DevicesDTO.firstFailure(list)?.error, "connect-failed")
        XCTAssertNil(DevicesDTO.firstFailure(json(#"{"ok":true}"#)))
        XCTAssertNil(DevicesDTO.firstFailure(json(#"{"ok":false,"error":"cancelled"}"#)))
    }

    func testQrLifecycleFollowsEvents() async {
        let (m, hub, fake) = make(["ccm:dev-qr-start": json(#"{"id":"orrery-9","payload":"WIFI:T:ADB;S:a;P:b;;"}"#), "ccm:dev-qr-cancel": json(#"{"ok":true}"#)])
        await m.reload()
        await m.startQr()
        XCTAssertTrue(m.qrOpen)
        XCTAssertEqual(m.qr?.status, .waiting)
        hub.emit(ChannelEvent(name: "ccm:dev-event", payload: json(#"{"type":"qr","id":"other","status":"connected"}"#)))
        XCTAssertEqual(m.qr?.status, .waiting)
        hub.emit(ChannelEvent(name: "ccm:dev-event", payload: json(#"{"type":"qr","id":"orrery-9","status":"connected"}"#)))
        XCTAssertEqual(m.qr?.status, .connected)
        await m.closeQr()
        XCTAssertNil(m.qr)
        XCTAssertFalse(m.qrOpen)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-qr-cancel" }?.1, [.string("orrery-9")])
    }

    func testQrStartFailureShowsError() async {
        let (m, _, _) = make(["ccm:dev-qr-start": json(#"{"ok":false,"error":"mdns-unavailable"}"#)])
        await m.reload()
        await m.startQr()
        XCTAssertNil(m.qr)
        XCTAssertNotNil(m.qrError)
        XCTAssertFalse(m.qrStarting)
    }

    func testDiscoverRunsOnlyOnCall() async {
        let (m, _, fake) = make(["ccm:dev-discover": json(#"[{"id":"x","result":{"ok":false,"error":"no-devices"}}]"#)])
        await m.reload()
        XCTAssertEqual(fake.called("ccm:dev-discover"), 0)
        await m.discover()
        XCTAssertEqual(fake.called("ccm:dev-discover"), 1)
        XCTAssertFalse(m.discovering)
        XCTAssertNotNil(m.note)
    }

    func testRememberedConnectsOfflineWifiOnly() async {
        let snap = json(#"{"adb":"35","autoConnect":false,"devices":[{"id":"192.168.1.9:5555","state":"offline","transport":"wifi","name":"Old","online":false},{"id":"R58M","state":"ready","transport":"usb","name":"Live","online":true}]}"#)
        let (m, _, fake) = make(["ccm:dev-snapshot": snap, "ccm:dev-connect-many": json(#"[{"id":"192.168.1.9:5555","result":{"ok":true}}]"#)])
        await m.reload()
        XCTAssertEqual(m.remembered.map(\.id), ["192.168.1.9:5555"])
        XCTAssertFalse(m.autoConnect)
        await m.connectRemembered()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-connect-many" }?.1, [.array([.string("192.168.1.9:5555")])])
        XCTAssertTrue(m.rowBusy.isEmpty)
    }

    func testAutoConnectToggleUpdatesSnapshot() async {
        let (m, _, fake) = make(["ccm:dev-auto-connect": json(#"{"ok":true}"#)])
        await m.reload()
        XCTAssertTrue(m.autoConnect)
        await m.setAutoConnect(false)
        XCTAssertFalse(m.autoConnect)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-auto-connect" }?.1, [.bool(false)])
    }

    func testRowActionsCallChannels() async {
        let (m, _, fake) = make(["ccm:dev-to-wifi": json(#"{"ok":true}"#), "ccm:dev-disconnect": json(#"[]"#), "ccm:dev-remove": json(#"{"ok":true}"#)])
        await m.reload()
        await m.run(.toWifi, "R58M")
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-to-wifi" }?.1, [.string("R58M")])
        await m.run(.disconnect, "192.168.1.31:5555")
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-disconnect" }?.1, [.array([.string("192.168.1.31:5555")])])
        await m.run(.forget, "x")
        XCTAssertEqual(fake.called("ccm:dev-remove"), 1)
    }

    func testScreenOnIsOfferedWhileThePanelIsOff() async {
        let off = json(#"{"adb":"35","devices":[{"id":"R58M","state":"ready","transport":"usb","name":"Live","online":true,"screenOff":true}]}"#)
        let (m, hub, fake) = make(["ccm:dev-snapshot": off, "ccm:dev-screen": json(#"{"ok":false,"error":"needs-agent"}"#)])
        await m.reload()
        XCTAssertEqual(m.rows.first?.adb?.screenOff, true)
        await m.screenOn("R58M")
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:dev-screen" }?.1, [.string("R58M"), .bool(true)])
        XCTAssertEqual(m.note, L.s("devices.screenOnFailed"))
        XCTAssertNotEqual(m.note, "devices.screenOnFailed")
        XCTAssertTrue(m.rowBusy.isEmpty)
        fake.set("ccm:dev-screen", json(#"{"ok":true,"via":"agent"}"#))
        await m.screenOn("R58M")
        XCTAssertNil(m.note)
        hub.emit(ChannelEvent(name: "ccm:dev-event", payload: json(#"{"type":"devices","devices":[{"id":"R58M","state":"ready","transport":"usb","name":"Live","online":true}]}"#)))
        XCTAssertEqual(m.rows.first?.adb?.screenOff, false)
    }

    func testPairedHintKeepsAddress() async {
        let (m, _, _) = make(["ccm:dev-pair": json(#"{"ok":true,"detail":"paired"}"#)])
        await m.reload()
        m.address = "192.168.1.5:37000"
        m.code = "123456"
        await m.pair()
        XCTAssertTrue(m.pairedHint)
        XCTAssertEqual(m.code, "")
        XCTAssertEqual(m.address, "192.168.1.5:37000")
    }

    func testErrorCodesMapToText() {
        XCTAssertEqual(DevErrorText.message(code: "bad code", detail: nil), "bad code")
        XCTAssertNotEqual(DevErrorText.message(code: "pair-failed", detail: nil), "pair-failed")
        XCTAssertTrue(DevErrorText.isIgnored("cancelled"))
    }

    func testToolHandlerOnlyOnTap() {
        let (m, _, _) = make()
        var got: [DeviceTool] = []
        m.onTool = { t, _ in got.append(t) }
        let row = DeviceRow(key: "a:x", kind: .phone, name: "x", model: "")
        m.tool(.capture, row)
        m.tool(.perf, row)
        XCTAssertEqual(got, [.capture, .perf])
    }
}

@MainActor
final class DeviceMenuModelTests: XCTestCase {
    func testListAndSizesFromCore() {
        let m = DeviceMenuModel()
        XCTAssertEqual(m.devices.map(\.id), ["responsive", "iphone", "ipad", "laptop", "desktop"])
        XCTAssertNil(m.sizeText(m.devices[0]))
        XCTAssertEqual(m.sizeText(m.devices[1]), "390×844")
        m.pick("iphone")
        m.toggleRotate()
        XCTAssertEqual(m.sizeText(m.devices[1]), "844×390")
    }

    func testRotateDisabledForResponsive() {
        let m = DeviceMenuModel()
        XCTAssertFalse(m.canRotate)
        m.toggleRotate()
        XCTAssertFalse(m.rotated)
        m.pick("laptop")
        m.toggleRotate()
        XCTAssertTrue(m.rotated)
        m.pick("unknown")
        XCTAssertEqual(m.device, "laptop")
    }

    func testZoomStepsClampAndReset() {
        let m = DeviceMenuModel(zoom: 100)
        m.zoomIn()
        XCTAssertEqual(m.zoom, 110)
        m.zoomReset()
        XCTAssertEqual(m.zoom, 100)
        for _ in 0..<20 { m.zoomIn() }
        XCTAssertEqual(m.zoom, 200)
        XCTAssertFalse(m.canZoomIn)
        for _ in 0..<20 { m.zoomOut() }
        XCTAssertEqual(m.zoom, 50)
        XCTAssertFalse(m.canZoomOut)
    }

    func testFrameFitFromCore() {
        XCTAssertNil(DevicesBridge.frameFit(id: "responsive", rotated: false, stageW: 800, stageH: 600, gutter: 24))
        let fit = DevicesBridge.frameFit(id: "iphone", rotated: true, stageW: 2000, stageH: 2000, gutter: 24)
        XCTAssertEqual([fit?.width, fit?.height], [844, 390])
        XCTAssertEqual(fit?.scale, 1)
    }
}
