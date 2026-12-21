import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureNotify
@testable import FeatureSettings

final class NotifyLevelTests: XCTestCase {
    func input(_ id: String, _ status: SessionStatus, files: Int = 0, project: String) -> NotifyInput {
        var t = TerminalSession(id: id, title: "T \(id)", cwd: project, status: status, waitingFor: status == .waiting ? "question" : nil)
        if files > 0 { t.diff = GitDiffStat(files: files, insertions: 1, deletions: 1) }
        return NotifyInput(session: SessionRef(id: id), project: project, terminal: t)
    }

    @MainActor
    func suite() -> UserDefaults {
        let name = "notify-level-\(UUID().uuidString)"
        let d = UserDefaults(suiteName: name)!
        d.removePersistentDomain(forName: name)
        return d
    }

    @MainActor
    func testStoreRoundTripLongestRootAndPersist() {
        let d = suite()
        let store = NotifyLevelStore(defaults: d)
        XCTAssertEqual(store.level(for: "/w/app"), .all)
        store.set(.waiting, root: "/w/app")
        store.set(.off, root: "/w/app/sub")
        XCTAssertEqual(store.level(for: "/w/app/x"), .waiting)
        XCTAssertEqual(store.level(for: "/w/app/sub"), .off)
        XCTAssertEqual(store.level(for: "/w/other"), .all)
        XCTAssertEqual(NotifyLevelStore(defaults: d).level(for: "/w/app"), .waiting)
        store.set(.all, root: "/w/app/sub")
        XCTAssertEqual(store.level(for: "/w/app/sub"), .waiting)
        XCTAssertNotNil(d.string(forKey: "ccm.notify.projects"))
    }

    @MainActor
    func testLevelKindsAllowedPerLevel() {
        let store = NotifyLevelStore(defaults: suite())
        store.set(.waiting, root: "/w/a")
        XCTAssertTrue(store.allows("/w/a", kind: NotifyKind.waiting.levelKind))
        XCTAssertTrue(store.allows("/w/a", kind: NotifyKind.security.levelKind))
        XCTAssertFalse(store.allows("/w/a", kind: NotifyKind.done.levelKind))
        XCTAssertFalse(store.allows("/w/a", kind: NotifyKind.error.levelKind))
        store.set(.off, root: "/w/a")
        XCTAssertFalse(store.allows("/w/a", kind: NotifyKind.waiting.levelKind))
        XCTAssertTrue(store.allows("/w/a", kind: NotifyKind.security.levelKind))
        XCTAssertFalse(store.allows("/w/a", kind: NotifyKind.error.levelKind))
        XCTAssertTrue(store.allows("/w/b", kind: NotifyKind.done.levelKind))
    }

    @MainActor
    func testNotifierAppliesLevelImmediatelyPerProject() {
        let store = NotifyLevelStore(defaults: suite())
        let n = Notifier(poster: RecordingPoster(), groupEnabled: { false }, levelAllows: { store.allows($0.project, kind: $0.kind.levelKind) })
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working, project: "/w/a"), input("b", .working, project: "/w/b")], now: t0)
        store.set(.off, root: "/w/a")
        let first = n.observe([input("a", .done, files: 1, project: "/w/a"), input("b", .done, files: 1, project: "/w/b")], now: t0)
        XCTAssertEqual(first.map(\.id), ["session:local/b"])
        n.observe([input("a", .working, project: "/w/a"), input("b", .working, project: "/w/b")], now: t0.addingTimeInterval(1))
        store.set(.waiting, root: "/w/b")
        let second = n.observe([input("a", .waiting, project: "/w/a"), input("b", .done, files: 1, project: "/w/b")], now: t0.addingTimeInterval(2))
        XCTAssertTrue(second.isEmpty)
        store.set(.all, root: "/w/a")
        n.observe([input("a", .working, project: "/w/a")], now: t0.addingTimeInterval(3))
        let third = n.observe([input("a", .waiting, project: "/w/a")], now: t0.addingTimeInterval(4))
        XCTAssertEqual(third.map(\.id), ["session:local/a"])
    }

    @MainActor
    func testSecurityPassesWhenLevelIsOff() {
        let store = NotifyLevelStore(defaults: suite())
        store.set(.off, root: "/w/a")
        let n = Notifier(poster: RecordingPoster(), groupEnabled: { false }, levelAllows: { store.allows($0.project, kind: $0.kind.levelKind) })
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working, project: "/w/a")], now: t0)
        var perm = input("a", .waiting, project: "/w/a")
        perm.permission = true
        XCTAssertTrue(n.observe([perm], now: t0.addingTimeInterval(1)).map(\.id).allSatisfy { $0.hasPrefix("security:local/a") })
    }

    @MainActor
    func testPolicyDecidesBeforeLevelFilter() {
        var open = false
        let n = Notifier(poster: RecordingPoster(), policy: NotifyPolicy(perProject: 1, window: 60), groupEnabled: { false }, levelAllows: { _ in open })
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working, project: "/w/a"), input("b", .working, project: "/w/a")], now: t0)
        XCTAssertTrue(n.observe([input("a", .waiting, project: "/w/a"), input("b", .working, project: "/w/a")], now: t0.addingTimeInterval(1)).isEmpty)
        open = true
        XCTAssertTrue(n.observe([input("a", .waiting, project: "/w/a"), input("b", .waiting, project: "/w/a")], now: t0.addingTimeInterval(2)).isEmpty)
    }

    @MainActor
    func testGroupingPrefOffKeepsSingleNotifications() {
        let n = Notifier(poster: RecordingPoster(), groupEnabled: { false })
        let t0 = Date(timeIntervalSince1970: 10_000)
        n.observe([input("a", .working, project: "/w/a"), input("b", .working, project: "/w/b")], now: t0)
        n.observe([input("a", .done, files: 1, project: "/w/a"), input("b", .working, project: "/w/b")], now: t0)
        let second = n.observe([input("a", .done, files: 1, project: "/w/a"), input("b", .done, files: 1, project: "/w/b")], now: t0.addingTimeInterval(2))
        XCTAssertEqual(second.map(\.id), ["session:local/b"])
        XCTAssertFalse(n.hasGroup)
    }

    @MainActor
    func testGroupingPrefDefaultsOnAndRadioMenuChecked() {
        let model = SettingsPrefStore(defaults: suite())
        XCTAssertTrue(model.flag("notifyGroup"))
        XCTAssertEqual(PrefDefs.def("notifyGroup")?.key, "ccm.notify.group")
        model.setFlag("notifyGroup", false)
        XCTAssertFalse(model.flag("notifyGroup"))
        let menu = KitMenu.build([
            MenuEntry(id: "on", title: "On", icon: .check, checked: true) {},
            MenuEntry(id: "off", title: "Off", icon: .check, checked: false) {},
            MenuEntry(id: "plain", title: "Plain", icon: .check) {},
        ])
        XCTAssertEqual(menu.items.map(\.state), [.on, .off, .off])
    }
}
