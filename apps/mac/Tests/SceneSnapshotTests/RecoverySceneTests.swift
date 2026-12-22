import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureSettings

@MainActor
final class RecoverySceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private func model(_ page: SettingsPage, _ extra: [String: JSONValue] = [:]) async -> SettingsModel {
        let d = SnapDefaults.make("scene-recovery")
        let m = SettingsModel(theme: ThemeStore(defaults: d, override: ThemeId.orreryDark.rawValue), defaults: d)
        m.doors.home = "/home/demo"
        m.doors.dataDir = { "/home/demo/data" }
        m.doors.readClipboard = { "Orrery 5.0.0\n## Diagnostics\nOS: macOS\n\n## host.log\n[host] demo line" }
        m.hub = ChannelHub(channels: FakeChannels(SettingsFixtures.replies.merging(extra) { _, b in b }))
        m.page = page
        await m.refreshPage()
        return m
    }

    private func spec(_ id: String, _ height: Int) -> SceneSpec {
        SceneSpec(id: id, width: 800, height: height, themes: [.orreryLight, .orreryDark])
    }

    func testRows() async {
        await SceneHarness.run(spec("recovery-rows", 900)) { _, _ in
            let m = await model(.about, [
                "ccm:backup-pick": RecoverySceneData.preview,
                "ccm:backup-apply": .object(["ok": .bool(true)]),
                "ccm:grant-folder": .string("/home/demo/work"),
            ])
            await m.restore.pick()
            await m.restore.apply()
            await m.access.grant()
            await m.bridge.load()
            return VStack(alignment: .leading, spacing: Space.lg) {
                SetGroup(L.s("set.page.data")) { RestoreRows(model: m) }
                SetGroup(L.s("m11.access.title")) { FileAccessRows(model: m) }
                SetGroup(L.s("m11.bug.group")) { BugReportRows(model: m) }
                SetGroup(L.s("m11.setup.group")) { BridgeSetupRows(model: m) }
            }.padding(Space.xl)
        }
    }

    func testRestoreDialog() async {
        await SceneHarness.run(spec("recovery-restore", 700)) { _, _ in
            let m = await model(.about, ["ccm:backup-pick": RecoverySceneData.preview])
            await m.restore.pick()
            return RestoreDialog(model: m)
        }
    }

    func testBugDialog() async {
        let items: JSONValue = .object(["ok": .bool(true), "limit": .number(52_428_800), "items": .array([
            .object(["name": .string("report.txt"), "bytes": .number(600), "kind": .string("report")]),
            .object(["name": .string("logs/host.log"), "bytes": .number(42_000), "kind": .string("log")]),
        ])])
        await SceneHarness.run(spec("recovery-bug", 700)) { _, _ in
            let m = await model(.about, ["ccm:bug-report-preview": items])
            await m.bug.open(page: "Orrery 5.0.0 (1)\nOS: macOS 27.0.0\nLocale: vi\nData: ~/data")
            return BugReportDialog(model: m)
        }
    }

    func testSetupDialog() async {
        await SceneHarness.run(spec("recovery-setup", 600)) { _, _ in
            let m = await model(.agents)
            return SetupDialog(model: m) {}
        }
    }
}

enum RecoverySceneData {
    static let preview: JSONValue = .object([
        "ok": .bool(true), "token": .string("t1"), "file": .string("orrery-backup-demo.json"), "app": .string("5.0.0"),
        "platform": .string("darwin"), "createdAt": .string("2026-12-20T08:30:00.000Z"),
        "sections": .array([
            .object(["id": .string("appearance"), "count": .number(3), "missingPaths": .array([])]),
            .object(["id": .string("names"), "count": .number(2), "missingPaths": .array([.string("/home/demo/work/gone")])]),
        ]),
        "github": .array([.string("demo-octo")]),
    ])
}
