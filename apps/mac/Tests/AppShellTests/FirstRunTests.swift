import XCTest
@testable import AppShell
import FeatureSettings
@testable import OrreryBridge
@preconcurrency import OrreryFFI
import OrreryUI
import Synchronization

final class FirstRunTests: XCTestCase {
    private var root = URL(fileURLWithPath: "/")
    private var suite = ""
    private var defaults = UserDefaults.standard

    override func setUpWithError() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("orrery-first-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        suite = "orrery.first.\(UUID().uuidString)"
        defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
    }

    override func tearDown() {
        defaults.removePersistentDomain(forName: suite)
        try? FileManager.default.removeItem(at: root)
    }

    private var dir: String { root.appendingPathComponent("ccm").path }
    private var noStore: LegacyWebStore { LegacyWebStore(root: root.appendingPathComponent("none"), scratch: root) }

    func testThisTestBuildIsNotARelease() {
        XCTAssertFalse(ReleaseBuild.compiled)
        XCTAssertEqual(CoreEnv.identity(releaseBuild: ReleaseBuild.compiled, bundleId: "dev.ccm.monitor", env: [:]), .dev)
    }

    func testAHeldPortStopsBeforeTheBackupTouchesTheFolder() {
        let copies = Mutex(0)
        let run = FirstRun(portFrees: { _ in false }, backup: { _ in copies.withLock { $0 += 1 }; return .already })
        XCTAssertEqual(run.check(dataDir: dir, port: 4317), .portInUse(4317))
        XCTAssertEqual(copies.withLock { $0 }, 0)
        XCTAssertFalse(FileManager.default.fileExists(atPath: dir))
    }

    func testBackupFailuresStopWithAClearMessage() {
        let full = FirstRun(portFrees: { _ in true }, backup: { _ in .diskFull })
        XCTAssertEqual(full.check(dataDir: "/d", port: 1), .diskFull("/d"))
        let bad = FirstRun(portFrees: { _ in true }, backup: { _ in .failed(reason: "a.json: x") })
        XCTAssertEqual(bad.check(dataDir: "/d", port: nil), .backupFailed(reason: "a.json: x", dir: "/d"))
        XCTAssertTrue(FirstRun.message(.diskFull("/d")).contains("/d"))
        let text = FirstRun.message(.backupFailed(reason: "a.json: x", dir: "/d"))
        XCTAssertTrue(text.contains("a.json: x") && text.contains("/d"))
        XCTAssertTrue(FirstRun.message(.portInUse(4317)).contains("4317"))
    }

    func testTheRealBackupRunsOnceInATempFolder() throws {
        try FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
        try Data("{}".utf8).write(to: URL(fileURLWithPath: dir + "/history.json"))
        let run = FirstRun(portFrees: { _ in true })
        XCTAssertNil(run.check(dataDir: dir, port: 1))
        XCTAssertNil(run.check(dataDir: dir, port: 1))
        let made = try FileManager.default.contentsOfDirectory(atPath: dir + "/backups")
        XCTAssertEqual(made.count, 1)
        XCTAssertTrue(FileManager.default.fileExists(atPath: dir + "/backups/\(made[0])/history.json"))
    }

    @MainActor
    func testSeedFillsLocaleThemeTourAndSeenOnce() {
        let old = ["ccm.locale": "vi", "ccm.theme": "galaxy", "ccm.tourDone": "1", "ccm.whatsNew.seen": "4.1.1", "ccm.other": "x"]
        FirstRun.seed(.init(values: old, readable: true), defaults: defaults)
        XCTAssertEqual(defaults.string(forKey: Prefs.language), "vi")
        XCTAssertEqual(defaults.string(forKey: ThemeStore.prefKey), ThemeId(resolving: "galaxy")?.rawValue)
        XCTAssertEqual(defaults.string(forKey: ChangelogBridge.seenKey), "4.1.1")
        XCTAssertFalse(WhatsNewModel.isFresh(defaults))
        XCTAssertNil(defaults.object(forKey: "ccm.other"))
        defaults.removeObject(forKey: Prefs.language)
        FirstRun.seed(.init(values: old, readable: true), defaults: defaults)
        XCTAssertNil(defaults.object(forKey: Prefs.language))
    }

    func testSeedKeepsWhatTheUserAlreadyChose() {
        defaults.set("en", forKey: Prefs.language)
        defaults.set("orrery-light", forKey: ThemeStore.prefKey)
        defaults.set("5.0.0", forKey: ChangelogBridge.seenKey)
        LegacySeed.apply(["ccm.locale": "vi", "ccm.theme": "galaxy", "ccm.themeFollow": "1", "ccm.whatsNew.seen": "4.1.1"], to: defaults)
        XCTAssertEqual(defaults.string(forKey: Prefs.language), "en")
        XCTAssertEqual(defaults.string(forKey: ThemeStore.prefKey), "orrery-light")
        XCTAssertNil(defaults.object(forKey: ThemeStore.followKey))
        XCTAssertEqual(defaults.string(forKey: ChangelogBridge.seenKey), "5.0.0")
    }

    func testFollowSystemUsesTheBaseTheme() {
        LegacySeed.apply(["ccm.theme": "orrery-light", "ccm.themeBase": "galaxy", "ccm.themeFollow": "1"], to: defaults)
        XCTAssertEqual(defaults.string(forKey: ThemeStore.prefKey), ThemeId(resolving: "galaxy")?.rawValue)
        XCTAssertTrue(defaults.bool(forKey: ThemeStore.followKey))
    }

    func testJunkValuesAreDropped() {
        LegacySeed.apply(["ccm.locale": "xx", "ccm.theme": "nope", "ccm.whatsNew.seen": String(repeating: "9", count: 300)], to: defaults)
        XCTAssertNil(defaults.object(forKey: Prefs.language))
        XCTAssertNil(defaults.object(forKey: ThemeStore.prefKey))
        XCTAssertNil(defaults.object(forKey: ChangelogBridge.seenKey))
    }

    func testAnUnreadableStoreIsTriedAgainAndAFreshInstallIsNot() {
        FirstRun.seed(.init(values: nil, readable: false), defaults: defaults)
        XCTAssertTrue(LegacySeed.pending(defaults))
        let fresh = FirstRun.legacy(dataDir: dir, port: 4317, store: noStore)
        XCTAssertEqual(fresh, .init(values: nil, readable: true))
        FirstRun.seed(fresh, defaults: defaults)
        XCTAssertFalse(LegacySeed.pending(defaults))
        XCTAssertTrue(FirstRun.needsLegacy(dataDir: dir, defaults: defaults))
    }

    private func brokenStore() throws -> LegacyWebStore {
        let web = root.appendingPathComponent("web")
        let inner = web.appendingPathComponent("a/a")
        try FileManager.default.createDirectory(at: inner.appendingPathComponent("LocalStorage"), withIntermediateDirectories: true)
        var one = Data()
        for text in ["http", "127.0.0.1"] {
            one.append(contentsOf: withUnsafeBytes(of: UInt32(text.utf8.count).littleEndian, Array.init))
            one.append(1)
            one.append(contentsOf: Array(text.utf8))
        }
        one.append(1)
        one.append(contentsOf: withUnsafeBytes(of: UInt16(4317).littleEndian, Array.init))
        try (one + one).write(to: inner.appendingPathComponent("origin"))
        try Data("not a database".utf8).write(to: inner.appendingPathComponent("LocalStorage/localstorage.sqlite3"))
        return LegacyWebStore(root: web, scratch: root)
    }

    func testAnOldExportIsNotUsedAgainWhenTheStoreCannotBeRead() throws {
        let store = try brokenStore()
        XCTAssertEqual(store.read(port: 4317), .unreadable)
        let data = URL(fileURLWithPath: dir)
        try FileManager.default.createDirectory(at: data, withIntermediateDirectories: true)
        try Data(#"{"local":{"ccm.locale":"en"}}"#.utf8).write(to: data.appendingPathComponent("webstorage-export.json"))
        XCTAssertEqual(FirstRun.legacy(dataDir: dir, port: 4317, store: store).values, ["ccm.locale": "en"])
        try Data("1".utf8).write(to: data.appendingPathComponent("webstorage-imported"))
        let later = FirstRun.legacy(dataDir: dir, port: 4317, store: store)
        XCTAssertEqual(later, .init(values: nil, readable: false))
        FirstRun.seed(later, defaults: defaults)
        XCTAssertTrue(LegacySeed.pending(defaults))
    }

    func testTheCoreImportsOldValuesOnceAndTheNextStartReadsThemFromPrefs() async throws {
        let env = ["CCM_DATA_DIR": dir, "CCM_PORT": "0", "CCM_KEYRING_SERVICE": "Orrery Test"]
        let host = try await CoreHost.prepare(version: "9.9.9", args: [], env: env)
        XCTAssertEqual(host.importLegacy(["ccm.locale": "vi"]), .done(added: 1, rejected: 0))
        host.shutdown()
        XCTAssertFalse(FirstRun.needsLegacy(dataDir: dir, defaults: done()))
        XCTAssertEqual(FirstRun.legacy(dataDir: dir, port: 4317, store: noStore).values?["ccm.locale"], "vi")
    }

    private func done() -> UserDefaults {
        LegacySeed.finish(defaults)
        return defaults
    }

    func testBridgesOnlyMoveFromASettledApp() {
        let home = URL(fileURLWithPath: "/Users/x")
        let settled = { (path: String, asked: Bool) in CoreLaunchPlan.settled(bundle: URL(fileURLWithPath: path), home: home, moveAsked: asked) }
        XCTAssertTrue(settled("/Applications/Orrery.app", false))
        XCTAssertTrue(settled("/Users/x/Applications/Orrery.app", false))
        XCTAssertFalse(settled("/Users/x/Downloads/Orrery.app", false))
        XCTAssertTrue(settled("/Users/x/Downloads/Orrery.app", true))
        XCTAssertFalse(settled("/Volumes/Orrery/Orrery.app", true))
        XCTAssertFalse(settled("/private/var/folders/a/AppTranslocation/b/d/Orrery.app", true))
        XCTAssertFalse(CoreLaunchPlan.settled(bundle: nil, home: home, moveAsked: true))
        XCTAssertFalse(CoreLaunchPlan().migrateBridges)
    }
}
