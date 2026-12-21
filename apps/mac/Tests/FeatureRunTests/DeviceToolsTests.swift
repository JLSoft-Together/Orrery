import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class DeviceToolsTests: XCTestCase {
    private static let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="

    private func suite() -> UserDefaults {
        let d = UserDefaults(suiteName: "devtools-\(UUID().uuidString)")!
        return d
    }

    private func hub(_ replies: [String: JSONValue]) -> (ChannelHub, FakeChannels) {
        let fake = FakeChannels(replies)
        return (ChannelHub(channels: fake), fake)
    }

    private func ok(_ extra: [String: JSONValue]) -> JSONValue {
        var o = extra
        o["ok"] = .bool(true)
        return .object(o)
    }

    func testPkgRule() {
        XCTAssertTrue(PkgRule.isValid("com.example.app"))
        XCTAssertTrue(PkgRule.isValid("a.b_c1"))
        XCTAssertFalse(PkgRule.isValid("example"))
        XCTAssertFalse(PkgRule.isValid("com..app"))
        XCTAssertFalse(PkgRule.isValid("1com.app"))
        XCTAssertFalse(PkgRule.isValid("com.app; rm"))
    }

    func testCaptureReady() async {
        let (h, fake) = hub(["ccm:dev-screencap": ok(["png": .string(Self.png), "width": .number(1), "height": .number(1)])])
        let m = DeviceCaptureModel(id: "abc", hub: h)
        await m.load()
        XCTAssertEqual(m.state.value?.width, 1)
        XCTAssertEqual(fake.calls.first?.1, [.string("abc")])
    }

    func testCaptureFailureAndBadImage() async {
        let (h, fake) = hub(["ccm:dev-screencap": .object(["ok": .bool(false), "error": .string("secure")])])
        let m = DeviceCaptureModel(id: "abc", hub: h)
        await m.load()
        XCTAssertNotNil(m.state.error)
        fake.set("ccm:dev-screencap", ok(["png": .string("data:image/png;base64,AA=="), "width": .number(2), "height": .number(3)]))
        await m.load()
        XCTAssertNotNil(m.state.error)
        fake.fail("ccm:dev-screencap", .offline)
        await m.load()
        XCTAssertNotNil(m.state.error)
    }

    func testUiTestReadAndSet() async {
        let state: JSONValue = .object([
            "sdk": .number(34), "night": .string("no"), "fontScale": .number(1), "density": .object(["physical": .number(420), "override": .null]),
            "animationsOff": .bool(false), "locale": .object(["supported": .bool(false)]), "changed": .array([]),
        ])
        let (h, fake) = hub(["ccm:dev-ui-read": ok(["state": state]), "ccm:dev-ui-set": ok(["state": state])])
        let m = DeviceUiTestModel(id: "abc", hub: h, defaults: suite())
        await m.load()
        XCTAssertEqual(m.state.value?.sdk, 34)
        XCTAssertEqual(m.state.value?.densityPhysical, 420)
        XCTAssertNil(m.state.value?.densityOverride)
        XCTAssertEqual(fake.calls.first?.1, [.string("abc"), .null])
        await m.set(.night(dark: true))
        let call = fake.calls.last { $0.0 == "ccm:dev-ui-set" }
        XCTAssertEqual(call?.1[1], .object(["key": .string("night"), "value": .string("yes")]))
        m.pkg = "com.ex.app"
        await m.restoreAll()
        XCTAssertEqual(fake.calls.last?.0, "ccm:dev-ui-restore")
        XCTAssertEqual(fake.calls.last?.1, [.string("abc"), .string("com.ex.app")])
    }

    func testUiTestSetFailureKeepsState() async {
        let state: JSONValue = .object(["fontScale": .number(1), "animationsOff": .bool(false), "locale": .object([:]), "changed": .array([])])
        let (h, fake) = hub(["ccm:dev-ui-read": ok(["state": state])])
        let m = DeviceUiTestModel(id: "abc", hub: h, defaults: suite())
        await m.load()
        fake.set("ccm:dev-ui-set", .object(["ok": .bool(false), "error": .string("unsupported")]))
        await m.set(.fontScale(1.3))
        XCTAssertNotNil(m.actionError)
        XCTAssertNotNil(m.state.value)
    }

    func testAppDataListAndDetailClosesHandle() async {
        let list = ok(["pkg": .string("com.ex"), "databases": .array([.object(["name": .string("a.db"), "size": .number(100), "wal": .bool(true)])]), "prefs": .array([.object(["name": .string("p.xml"), "size": .null])]), "skipped": .number(1)])
        let open = ok(["handle": .string("h1"), "name": .string("a.db"), "size": .number(100), "tables": .array([.object(["name": .string("t"), "type": .string("table"), "sql": .string(""), "rows": .number(3)])]), "wal": .string("wal"), "walFrames": .number(2)])
        let (h, fake) = hub(["ccm:appdata-list": list, "ccm:appdata-db-open": open, "ccm:appdata-db-close": .bool(true)])
        let m = DeviceAppDataModel(id: "abc", hub: h, defaults: suite())
        m.pkg = "com.ex"
        await m.load()
        XCTAssertEqual(m.state.value?.databases.first?.wal, true)
        XCTAssertEqual(m.state.value?.skipped, 1)
        await m.openDb("a.db")
        XCTAssertEqual(m.detail.value?.name, "a.db")
        await m.end()
        XCTAssertEqual(fake.called("ccm:appdata-db-close"), 1)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:appdata-db-close" }?.1, [.string("h1")])
        XCTAssertNil(m.openName)
    }

    func testAppDataNeedsValidPkg() async {
        let (h, fake) = hub([:])
        let m = DeviceAppDataModel(id: "abc", hub: h, defaults: suite())
        m.pkg = "nope"
        await m.load()
        XCTAssertEqual(fake.calls.count, 0)
    }

    func testPerfMeasureSortsAndConfirmsClear() async {
        let s1: JSONValue = .object(["id": .string("1"), "at": .number(5), "kind": .string("measure"), "frames": .object(["jankyPct": .number(10)]), "memory": .object(["totalPss": .number(100)])])
        let s2: JSONValue = .object(["id": .string("2"), "at": .number(9), "kind": .string("cold"), "coldStart": .object(["totalMs": .number(400), "launchState": .string("COLD")])])
        let (h, fake) = hub(["ccm:perf-history": ok(["samples": .array([s1])]), "ccm:perf-measure": ok(["samples": .array([s1, s2])]), "ccm:perf-clear": ok(["samples": .array([])])])
        let m = DevicePerfModel(id: "abc", label: "Pixel", hub: h, defaults: suite())
        m.pkg = "com.ex"
        await m.load()
        XCTAssertEqual(m.state.value?.count, 1)
        await m.measure()
        XCTAssertEqual(m.state.value?.map(\.id), ["2", "1"])
        XCTAssertEqual(m.state.value?.first?.coldMs, 400)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:perf-measure" }?.1, [.string("abc"), .string("com.ex"), .string("Pixel")])
        m.pending = .clear
        XCTAssertEqual(fake.called("ccm:perf-clear"), 0)
        await m.confirm()
        XCTAssertEqual(fake.called("ccm:perf-clear"), 1)
        XCTAssertEqual(m.state.value?.count, 0)
        XCTAssertNil(m.pending)
    }

    func testFilesNavigateAndDelete() async {
        let list = ok(["path": .string("/sdcard"), "entries": .array([
            .object(["name": .string("b.txt"), "kind": .string("file"), "size": .number(4), "modified": .null]),
            .object(["name": .string("a"), "kind": .string("dir"), "size": .null, "modified": .string("2024-01-02 10:11")]),
        ]), "skipped": .number(0)])
        let (h, fake) = hub(["ccm:devfs-list": list, "ccm:devfs-delete": ok([:]), "ccm:devfs-mkdir": ok([:])])
        let m = DeviceFilesModel(id: "abc", hub: h, defaults: suite())
        await m.load()
        XCTAssertEqual(m.state.value?.entries.map(\.name), ["a", "b.txt"])
        await m.open(m.state.value!.entries[0])
        XCTAssertEqual(m.path, "/sdcard/a")
        XCTAssertEqual(fake.calls.last?.1, [.string("abc"), .object(["kind": .string("sdcard")]), .string("/sdcard/a")])
        await m.up()
        XCTAssertEqual(m.path, "/sdcard")
        XCTAssertTrue(m.atRoot)
        await m.up()
        XCTAssertEqual(m.path, "/sdcard")
        m.pending = .delete(m.state.value!.entries[1])
        XCTAssertEqual(fake.called("ccm:devfs-delete"), 0)
        await m.confirm()
        XCTAssertEqual(fake.calls.first { $0.0 == "ccm:devfs-delete" }?.1, [.string("abc"), .object(["kind": .string("sdcard")]), .string("/sdcard/b.txt"), .bool(false)])
        m.newFolder = "x/y"
        XCTAssertFalse(m.folderNameValid)
        m.newFolder = "docs"
        await m.makeFolder()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:devfs-mkdir" }?.1.last, .string("docs"))
        XCTAssertEqual(m.newFolder, "")
    }

    func testFilesParentAndAppScope() async {
        XCTAssertEqual(DeviceFilesModel.parent("/files/cache", root: "/"), "/files")
        XCTAssertEqual(DeviceFilesModel.parent("/files", root: "/"), "/")
        XCTAssertEqual(DeviceFilesModel.parent("/sdcard/a/b", root: "/sdcard"), "/sdcard/a")
        XCTAssertEqual(DeviceFilesModel.join("/", "files"), "/files")
        let (h, fake) = hub(["ccm:devfs-list": ok(["path": .string("/"), "entries": .array([]), "skipped": .number(0)])])
        let m = DeviceFilesModel(id: "abc", hub: h, defaults: suite())
        await m.switchScope(.app)
        XCTAssertEqual(fake.calls.count, 0)
        m.pkg = "com.ex.app"
        await m.load()
        XCTAssertEqual(fake.calls.last?.1[1], .object(["kind": .string("app"), "pkg": .string("com.ex.app")]))
        XCTAssertEqual(m.path, "/")
    }

    func testSessionFactory() {
        let (h, _) = hub([:])
        let m = DevicesModel(hub: h)
        let adb = DeviceRow(key: "a:x", kind: .phone, name: "Pixel", model: "Pixel", adb: AdbDevice(id: "x"))
        XCTAssertNotNil(m.makeToolSession(.perf, adb))
        let avdOnly = DeviceRow(key: "v:y", kind: .emulator, name: "Y", model: "", avd: AvdInfo(name: "y"))
        XCTAssertNil(m.makeToolSession(.perf, avdOnly))
    }
}
