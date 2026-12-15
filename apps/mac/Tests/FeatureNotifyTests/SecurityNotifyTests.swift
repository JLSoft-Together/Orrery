import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureNotify
@testable import FeatureSettings

final class SecurityNotifyTests: XCTestCase {
    func input(_ id: String, _ status: SessionStatus, waiting: String?, permission: Bool = false) -> NotifyInput {
        let t = TerminalSession(id: id, title: id, cwd: "/w/orrery", status: status, waitingFor: waiting)
        return NotifyInput(session: SessionRef(id: id), project: "/w/orrery", terminal: t, permission: permission)
    }

    func testPermissionPromptBecomesSecurity() {
        var t = NotifyTracker()
        _ = t.events([input("a", .working, waiting: nil), input("b", .working, waiting: nil), input("c", .working, waiting: nil)])
        let e = t.events([input("a", .waiting, waiting: "permission prompt"), input("b", .waiting, waiting: "question"), input("c", .waiting, waiting: nil, permission: true)])
        XCTAssertEqual(e.map(\.kind), [.security, .waiting, .security])
    }

    func testSecurityBypassesLimitAndGrouping() {
        var p = NotifyPolicy(perProject: 1, window: 60)
        let t0 = Date(timeIntervalSince1970: 1000)
        let w = NotifyEvent(session: SessionRef(id: "a"), project: "/w/x", title: "a", kind: .waiting)
        let s = NotifyEvent(session: SessionRef(id: "a"), project: "/w/x", title: "a", kind: .security, detail: "permission prompt")
        XCTAssertEqual(p.decide(w, now: t0), .deliver(w, coalesced: 0))
        XCTAssertEqual(p.decide(w, now: t0), .hold)
        for i in 0..<5 { XCTAssertEqual(p.decide(s, now: t0.addingTimeInterval(Double(i))), .deliver(s, coalesced: 0)) }
        XCTAssertEqual(p.heldCount("/w/x"), 1)
        let a = OutgoingNotification.make(s, coalesced: 0, now: t0)
        let b = OutgoingNotification.make(s, coalesced: 0, now: t0.addingTimeInterval(1))
        XCTAssertNotEqual(a.id, b.id)
        XCTAssertEqual(a.thread, "security")
        XCTAssertTrue(a.urgent)
        XCTAssertFalse(a.viewChanges)
        let normal = OutgoingNotification.make(w, coalesced: 0)
        XCTAssertFalse(normal.urgent)
        XCTAssertEqual(normal.id, "session:local/a")
    }

    @MainActor
    func testNotifierStillRespectsSettingsForSecurity() async {
        let poster = RecordingPoster()
        let n = Notifier(poster: poster, enabled: { false })
        n.observe([input("a", .working, waiting: nil)])
        XCTAssertEqual(n.observe([input("a", .waiting, waiting: "permission prompt")]), [])
    }

    func testDoneOffersViewChangesOnlyLocal() {
        let local = NotifyEvent(session: SessionRef(id: "a"), project: "/w/x", title: "a", kind: .done)
        XCTAssertTrue(OutgoingNotification.make(local, coalesced: 0).viewChanges)
        let remote = NotifyEvent(session: SessionRef(machine: "mini", id: "a"), project: "/w/x", title: "a", kind: .done)
        XCTAssertFalse(OutgoingNotification.make(remote, coalesced: 0).viewChanges)
    }

    @MainActor
    func testSettingsPagesAndShortcutList() {
        let s = SettingsModel(theme: ThemeStore(), defaults: UserDefaults(suiteName: "set-\(UUID().uuidString)")!)
        XCTAssertEqual(s.page, .general)
        XCTAssertEqual(s.shortcuts.map(\.command), CommandId.allCases)
        XCTAssertEqual(s.shortcuts.first { $0.command == .palette }?.display, "⌘K")
        XCTAssertNil(s.shortcuts.first { $0.command == .nextTheme }?.display)
        XCTAssertFalse(s.about.version.isEmpty)
        XCTAssertEqual(SettingsPage.allCases.count, 11)
    }
}
