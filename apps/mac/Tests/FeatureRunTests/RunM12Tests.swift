import XCTest
@testable import OrreryBridge
import OrreryUI
@testable import FeatureRun

@MainActor
final class ReinstallTests: XCTestCase {
    private func make(_ reply: JSONValue, install: String = #"{"ok":false,"error":"signature"}"#) async -> (DevicesModel, FakeChannels) {
        let replies = RunFixtures.replies.merging([
            "ccm:apk-pick": .string("/tmp/app.apk"),
            "ccm:apk-analyze": m5JSON(#"{"ok":true,"report":{"fileSize":10,"manifest":{"pkg":"a.b","versionName":"1"}}}"#),
            "ccm:dev-install": m5JSON(install),
            "ccm:dev-reinstall": reply,
        ]) { $1 }
        let fake = FakeChannels(replies)
        let m = DevicesModel(hub: ChannelHub(channels: fake))
        await m.reload()
        m.toggleAll()
        await m.startInstall()
        await m.confirmInstall()
        return (m, fake)
    }

    private func first(_ m: DevicesModel) -> InstallFlow.Result { m.install!.results[0] }

    func testOfferedOnlyForSignatureOrDowngradeAndSendsSerialPackageFile() async {
        let (m, fake) = await make(m5JSON(#"{"ok":true}"#))
        XCTAssertTrue(m.install!.canReinstall(first(m)))
        XCTAssertEqual(fake.called("ccm:dev-reinstall"), 0)
        let serial = first(m).target.serial
        await m.reinstall(serial)
        XCTAssertNil(first(m).error)
        XCTAssertEqual(fake.calls.first { $0.0 == "ccm:dev-reinstall" }?.1, [.string(serial), .string("a.b"), .string("/tmp/app.apk")])
        let (other, _) = await make(.null, install: #"{"ok":false,"error":"storage"}"#)
        XCTAssertFalse(other.install!.canReinstall(first(other)))
    }

    func testCancelledUninstallsNothing() async {
        let (m, _) = await make(m5JSON(#"{"ok":false,"error":"cancelled"}"#))
        let before = first(m).error
        await m.reinstall(first(m).target.serial)
        XCTAssertEqual(first(m).error, before)
        XCTAssertEqual(first(m).note, L.s("m12.reinstall.cancelled"))
        XCTAssertEqual(m.install?.phase, .done)
    }

    func testInstallFailureAfterUninstallSaysRemoved() async {
        let (m, _) = await make(m5JSON(#"{"ok":false,"error":"storage","detail":"no space"}"#))
        let name = first(m).target.name
        await m.reinstall(first(m).target.serial)
        let reason = L.s("m5.install.err.storage") + " no space"
        XCTAssertEqual(first(m).error, L.f("m12.reinstall.removed", "a.b", name, reason))
        XCTAssertFalse(m.install!.canReinstall(first(m)))
    }

    func testUninstallFailureKeepsAppAndTimeoutIsUnknown() async {
        let (kept, _) = await make(m5JSON(#"{"ok":false,"error":"uninstall-failed"}"#))
        await kept.reinstall(first(kept).target.serial)
        XCTAssertEqual(first(kept).error, L.f("m12.reinstall.kept", "a.b"))
        let (lost, _) = await make(m5JSON(#"{"ok":false,"error":"timeout"}"#))
        let name = first(lost).target.name
        await lost.reinstall(first(lost).target.serial)
        XCTAssertEqual(first(lost).error, L.f("m12.reinstall.unknown", "a.b", name, L.s("m5.install.err.timeout")))
    }
}

@MainActor
final class ProjectPathTests: XCTestCase {
    private var base = URL(fileURLWithPath: "/")

    override func setUp() async throws {
        base = FileManager.default.temporaryDirectory.appendingPathComponent("m12-path-\(UUID().uuidString)")
        let fm = FileManager.default
        try fm.createDirectory(at: base.appendingPathComponent("p/src"), withIntermediateDirectories: true)
        try fm.createDirectory(at: base.appendingPathComponent("p2"), withIntermediateDirectories: true)
        try Data("x".utf8).write(to: base.appendingPathComponent("p/src/a.ts"))
        try Data("x".utf8).write(to: base.appendingPathComponent("p2/secret"))
        try fm.createSymbolicLink(at: base.appendingPathComponent("p/out"), withDestinationURL: base.appendingPathComponent("p2"))
    }

    override func tearDown() async throws {
        try? FileManager.default.removeItem(at: base)
    }

    func testOnlyFilesInsideTheProject() {
        let root = base.appendingPathComponent("p").path
        XCTAssertEqual(ProjectPath.inside(root + "/src/a.ts", root: root), URL(fileURLWithPath: root + "/src/a.ts").standardizedFileURL.path)
        for bad in [root + "/../p2/secret", base.path + "/p2/secret", root + "/out/secret", "/etc/hosts", "src/a.ts", root] {
            XCTAssertNil(ProjectPath.inside(bad, root: root), bad)
        }
        XCTAssertNil(ProjectPath.inside("/etc/hosts", root: "/"))
    }

    func testLogReferencesOnlyExistingProjectFilesWithALine() {
        let root = base.appendingPathComponent("p").path
        var out: [LogRef] = []
        LogRef.add(["at src/a.ts:3:5 failed", "see /etc/hosts:1", "out/secret:2", "src/a.ts:3:9 again", "src/missing.ts:4", "src/a.ts"], root: root, into: &out)
        XCTAssertEqual(out.map(\.line), [3])
        XCTAssertTrue(out.first?.path.hasSuffix("/p/src/a.ts") == true)
    }
}
