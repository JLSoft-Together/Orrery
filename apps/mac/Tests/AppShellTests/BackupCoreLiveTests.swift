import XCTest
import Synchronization
@testable import OrreryBridge
@preconcurrency import OrreryFFI
@testable import AppShell
import OrreryUI
@testable import FeatureSettings

@MainActor
final class BackupCoreLiveTests: XCTestCase {
    func testExportAndImportAgainstTheRealCoreInATemporaryFolder() async throws {
        let base = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-mac-backup-\(UUID().uuidString.prefix(8))")
        try FileManager.default.createDirectory(at: base.appendingPathComponent("data/claude/projects"), withIntermediateDirectories: true)
        let root = base.resolvingSymlinksInPath().path
        let suite = "orrery.test.backup.\(UUID().uuidString)"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        defer {
            UserDefaults.standard.removePersistentDomain(forName: suite)
            try? FileManager.default.removeItem(at: base)
        }
        CoreEnv.apply([
            "CCM_DATA_DIR": root + "/data", "CCM_PORT": String(Int.random(in: 47100...47900)), "CLAUDE_CONFIG_DIR": root + "/data/claude",
            "CCM_CODEX": "0", "CCM_VERIFY_PROCESSES": "0",
        ])
        defaults.set("galaxy", forKey: ThemeStore.prefKey)
        defaults.set("0", forKey: "ccm.minimap")
        defaults.set("ghp_abcdefghijklmnopqrstuvwxyz012345", forKey: "ccm.apiToken")
        let file = root + "/backup.json"
        var hooks = MacUiHooks(show: {}, settings: {}, quit: {})
        hooks.badge = { _, _ in }
        hooks.attention = { _ in }
        hooks.confirm = { _ in 0 }
        hooks.saveAs = { _ in file }
        hooks.pick = { _ in [file] }
        nonisolated(unsafe) let store = defaults
        hooks.pageStorage = { PagePrefs.export(store) }
        let host = try await CoreHost.prepare(version: "9.9.9", args: [])
        defer { host.shutdown() }
        host.attach(ui: MacUi(hooks: hooks), fx: MacEffects(hooks: hooks))
        try host.boot()
        let slot = CoreSlot()
        await slot.set(host)
        let channels = FfiChannels(slot: slot)

        let exported = try await channels.call("ccm:backup-export", []).get()
        XCTAssertEqual(exported["ok"]?.bool, true, "\(exported)")
        let text = try String(contentsOfFile: file, encoding: .utf8)
        XCTAssertTrue(text.contains("ccm.theme"))
        XCTAssertTrue(text.contains("ccm.minimap"))
        XCTAssertFalse(text.contains("ghp_"))
        XCTAssertFalse(text.contains("ccm.apiToken"))

        defaults.set("orrery-light", forKey: ThemeStore.prefKey)
        defaults.set("1", forKey: "ccm.minimap")
        let restore = RestoreModel()
        restore.hub = ChannelHub(channels: channels)
        restore.applyLocal = { PagePrefs.apply($0, to: defaults) }
        await restore.pick()
        XCTAssertTrue(restore.selected.isSuperset(of: ["appearance", "settings"]), "\(restore.failure ?? "")")
        await restore.apply()
        XCTAssertGreaterThan(restore.done?.settings ?? 0, 30, "\(restore.failure ?? "")")
        XCTAssertEqual(defaults.string(forKey: ThemeStore.prefKey), "galaxy")
        XCTAssertEqual(defaults.string(forKey: "ccm.minimap"), "0")

        let copies = try FileManager.default.contentsOfDirectory(atPath: root + "/data/backups").filter { $0.hasPrefix("pre-import-") }
        XCTAssertEqual(copies.count, 1)
        let copy = try String(contentsOfFile: root + "/data/backups/" + copies[0], encoding: .utf8)
        XCTAssertTrue(copy.contains("orrery-light"))
    }
}
