import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureNotify
@testable import FeatureSettings

final class NotifyTests: XCTestCase {
    func input(_ id: String, _ status: SessionStatus, project: String = "/w/orrery", files: Int = 0) -> NotifyInput {
        var t = TerminalSession(id: id, title: "T \(id)", cwd: project, status: status, waitingFor: status == .waiting ? "permission" : nil)
        if files > 0 { t.diff = GitDiffStat(files: files, insertions: 1, deletions: 1) }
        return NotifyInput(session: SessionRef(id: id), project: project, terminal: t)
    }

    func testTrackerPrimesThenEmitsTransitionsOnly() {
        var t = NotifyTracker()
        XCTAssertEqual(t.events([input("a", .waiting), input("b", .working)]), [])
        XCTAssertEqual(t.events([input("a", .waiting), input("b", .working)]), [])
        let e = t.events([input("a", .working), input("b", .done, files: 2), input("c", .error)])
        XCTAssertEqual(e.map(\.kind), [.done, .error])
        XCTAssertEqual(t.events([input("a", .idle), input("b", .done, files: 2), input("c", .error)]), [])
        XCTAssertEqual(t.events([input("a", .waiting)]).first?.detail, "permission")
    }

    func testPolicyRateLimitsPerProjectAndCoalesces() {
        var p = NotifyPolicy(perProject: 2, window: 60)
        let t0 = Date(timeIntervalSince1970: 1000)
        let e = NotifyEvent(session: SessionRef(id: "a"), project: "/w/x", title: "a", kind: .waiting)
        var other = e
        other.project = "/w/y"
        XCTAssertEqual(p.decide(e, now: t0), .deliver(e, coalesced: 0))
        XCTAssertEqual(p.decide(e, now: t0), .deliver(e, coalesced: 0))
        XCTAssertEqual(p.decide(e, now: t0.addingTimeInterval(5)), .hold)
        XCTAssertEqual(p.decide(e, now: t0.addingTimeInterval(6)), .hold)
        XCTAssertEqual(p.decide(other, now: t0.addingTimeInterval(6)), .deliver(other, coalesced: 0))
        XCTAssertEqual(p.heldCount("/w/x"), 2)
        XCTAssertEqual(p.decide(e, now: t0.addingTimeInterval(61)), .deliver(e, coalesced: 2))
        XCTAssertEqual(p.heldCount("/w/x"), 0)
    }

    func testOutgoingGroupsBySessionAndProject() {
        let n = OutgoingNotification.make(NotifyEvent(session: SessionRef(machine: "mac-mini", id: "r4"), project: "/w/photo", title: "Crop", kind: .waiting, detail: "question"), coalesced: 3)
        XCTAssertEqual(n.id, "session:mac-mini/r4")
        XCTAssertEqual(n.thread, "project:/w/photo")
        XCTAssertTrue(n.title.hasPrefix("photo: "))
        XCTAssertTrue(n.body.contains("question"))
        XCTAssertTrue(n.body.contains("3"))
        XCTAssertLessThanOrEqual(n.body.count, 240)
    }

    @MainActor
    func testNotifierRespectsSettingAndForeground() async {
        let poster = RecordingPoster()
        var enabled = true
        var active = false
        let n = Notifier(poster: poster, enabled: { enabled }, appActive: { active })
        n.observe([input("a", .working)])
        XCTAssertEqual(n.observe([input("a", .waiting)]).count, 1)
        active = true
        XCTAssertEqual(n.observe([input("a", .error)]).count, 0)
        active = false
        enabled = false
        XCTAssertEqual(n.observe([input("a", .waiting)]).count, 0)
        try? await Task.sleep(for: .milliseconds(50))
        let posted = await poster.posted
        XCTAssertEqual(posted.count, 1)
    }

    @MainActor
    func testSettingsPersistAndNotify() {
        let d = UserDefaults(suiteName: "settings-\(UUID().uuidString)")!
        let theme = ThemeStore(defaults: d)
        let s = SettingsModel(theme: theme, defaults: d)
        XCTAssertEqual(s.terminalFontSize, SettingsModel.defaultFontSize)
        XCTAssertTrue(s.notifications)
        var sizes: [Int] = []
        s.onFontSize = { sizes.append($0) }
        s.terminalFontSize = 15
        s.terminalFontSize = 99
        s.defaultAgent = .codex
        s.notifications = false
        let again = SettingsModel(theme: theme, defaults: d)
        XCTAssertEqual(again.terminalFontSize, 15)
        XCTAssertEqual(again.defaultAgent, .codex)
        XCTAssertFalse(again.notifications)
        XCTAssertEqual(sizes, [15])
        XCTAssertEqual(d.string(forKey: Prefs.launchAgent), "codex")
    }

    @MainActor
    func testLanguageSwitchesStrings() {
        let d = UserDefaults(suiteName: "lang-\(UUID().uuidString)")!
        let s = SettingsModel(theme: ThemeStore(defaults: d), defaults: d)
        var fired = 0
        s.onLanguage = { fired += 1 }
        s.language = .vi
        XCTAssertEqual(L.s("settings.title"), "Cài đặt")
        s.language = .en
        XCTAssertEqual(L.s("settings.title"), "Settings")
        s.language = .system
        XCTAssertEqual(fired, 3)
        XCTAssertEqual(SettingsModel.savedLanguage(d), .system)
    }
}
