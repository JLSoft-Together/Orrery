import XCTest
import OrreryBridge
@testable import FeatureRun

@MainActor
final class DeviceAppDataBackupTests: XCTestCase {
    private func ok(_ extra: [String: JSONValue]) -> JSONValue {
        var o = extra
        o["ok"] = .bool(true)
        return .object(o)
    }

    private func err(_ code: String) -> JSONValue {
        .object(["ok": .bool(false), "error": .string(code)])
    }

    private func model(_ extra: [String: JSONValue]) async -> (DeviceAppDataModel, FakeChannels) {
        let list = ok(["pkg": .string("com.ex"), "databases": .array([]), "prefs": .array([]), "skipped": .number(0)])
        var replies: [String: JSONValue] = ["ccm:appdata-list": list]
        for (k, v) in extra { replies[k] = v }
        let fake = FakeChannels(replies)
        let m = DeviceAppDataModel(id: "abc", hub: ChannelHub(channels: fake), defaults: UserDefaults(suiteName: "backup-\(UUID().uuidString)")!)
        m.pkg = "com.ex"
        await m.load()
        return (m, fake)
    }

    func testExportSuccessReportsFileAndKeepsNoRetry() async {
        let (m, fake) = await model(["ccm:appdata-export": ok(["name": .string("com.ex-appdata.tar"), "inDir": .string("/out"), "bytes": .number(2048), "files": .number(3), "skipped": .number(2)])])
        await m.runExport()
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:appdata-export" }?.1, [.string("abc"), .string("com.ex")])
        XCTAssertEqual(m.actionNote?.error, false)
        XCTAssertTrue(m.actionNote?.text.contains("com.ex-appdata.tar") ?? false)
        XCTAssertTrue(m.actionNote?.text.contains("/out") ?? false)
        XCTAssertNil(m.backup.retry)
        XCTAssertNil(m.backup.running)
        XCTAssertFalse(m.working)
    }

    func testExportFailureOffersRetryAndCancelIsSilent() async {
        let (m, fake) = await model(["ccm:appdata-export": err("not-debuggable")])
        await m.runExport()
        XCTAssertEqual(m.actionNote?.error, true)
        XCTAssertEqual(m.backup.retry, .export)
        fake.set("ccm:appdata-export", err("cancelled"))
        await m.retryBackup()
        XCTAssertEqual(fake.called("ccm:appdata-export"), 2)
        XCTAssertNil(m.actionNote)
        XCTAssertNil(m.backup.retry)
    }

    func testImportNeedsConfirmThenSendsDeviceAndReloads() async {
        let (m, fake) = await model(["ccm:appdata-import": ok(["pkg": .string("com.ex"), "files": .number(4), "bytes": .number(10)])])
        m.requestImport()
        XCTAssertTrue(m.backup.pendingImport)
        XCTAssertEqual(fake.called("ccm:appdata-import"), 0)
        await m.confirmImport(device: "Pixel 7")
        XCTAssertFalse(m.backup.pendingImport)
        XCTAssertEqual(fake.calls.last { $0.0 == "ccm:appdata-import" }?.1, [.string("abc"), .string("com.ex"), .string("Pixel 7")])
        XCTAssertEqual(fake.called("ccm:appdata-list"), 2)
        XCTAssertEqual(m.actionNote?.error, false)
    }

    func testImportMismatchShowsErrorAndRetryAsksAgain() async {
        let (m, _) = await model(["ccm:appdata-import": err("pkg-mismatch")])
        m.requestImport()
        await m.confirmImport(device: "Pixel")
        XCTAssertEqual(m.actionNote?.error, true)
        XCTAssertEqual(m.backup.retry, .restore)
        XCTAssertFalse(m.backup.pendingImport)
        await m.retryBackup()
        XCTAssertTrue(m.backup.pendingImport)
    }

    func testBackupBlockedWithoutListingOrWhileWorking() async {
        let fake = FakeChannels([:])
        let m = DeviceAppDataModel(id: "abc", hub: ChannelHub(channels: fake), defaults: UserDefaults(suiteName: "backup-\(UUID().uuidString)")!)
        m.requestImport()
        XCTAssertFalse(m.backup.pendingImport)
        await m.runExport()
        XCTAssertEqual(fake.called("ccm:appdata-export"), 0)
    }

    func testBackupErrorCodesHaveText() {
        for code in ["bad-archive", "unsafe-archive", "pkg-mismatch", "empty"] {
            XCTAssertTrue(DeviceToolText.extra.contains(code), code)
        }
    }
}
