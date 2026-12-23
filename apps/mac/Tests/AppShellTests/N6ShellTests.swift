import Synchronization
import XCTest
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureAgentTools
import FeatureNotify
import FeatureSettings
@testable import Router
@testable import AppShell

@MainActor
final class N6ShellTests: XCTestCase {
    private func app(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        let a = AppModel(monitor: MonitorStore(source: FixtureSource(), seed: SampleData.snapshot()), theme: ThemeStore(defaults: d), defaults: d)
        a.workspace.layout = WorkspaceLayout()
        return a
    }

    private var refs: [SessionRef] { SampleData.snapshot().terminals.map { SessionRef(machine: MachineInfo.localId, id: $0.id) } }

    func testBulkMergeAndSplitMoveTabs() {
        let a = app("n6.regroup")
        let pair = Array(refs.prefix(2))
        XCTAssertTrue(a.bulkMenu(pair).map(\.id).contains("clearSelection"))
        a.bulkMenu(pair).first { $0.id == "groupAll" }?.run()
        XCTAssertEqual(a.workspace.layout.groups.map(\.tabs.count), [2])
        XCTAssertEqual(a.bulkMenu(pair).first { $0.id == "groupAll" }?.disabled, true)
        a.bulkMenu(pair).first { $0.id == "ungroupAll" }?.run()
        XCTAssertEqual(a.workspace.layout.groups.count, 2)
    }

    func testRowMenuMovesBetweenGroupsAndBackOut() {
        let a = app("n6.move")
        a.openSession(refs[0])
        a.openBeside(refs[1])
        let move = a.sessionMenu(refs[1]).first { $0.id.hasPrefix("moveTo.") }
        XCTAssertNotNil(move)
        move?.run()
        XCTAssertEqual(a.workspace.layout.groups.count, 1)
        a.sessionMenu(refs[1]).first { $0.id == "moveOut" }?.run()
        XCTAssertEqual(a.workspace.layout.groups.count, 2)
    }

    func testCompactOpensOnlyForAgentPanes() {
        let a = app("n6.compact")
        a.openSession(refs[0])
        let tab = a.workspace.layout.allTabs[0]
        XCTAssertNotNil(a.compactAction(tab))
        XCTAssertNotNil(a.sessionMenu(refs[0]).first { $0.id == "compact" })
        XCTAssertNotNil(a.paletteItems().first { $0.id == "agent.compact" })
        a.compactAction(tab)?()
        guard case .handoffCompact = a.overlay else { return XCTFail("compact dialog did not open") }
        a.overlay = nil
        a.newShell()
        XCTAssertNil(a.compactAction(a.workspace.focusedTab!))
        XCTAssertNil(a.paletteItems().first { $0.id == "agent.compact" })
    }

    func testContextSourcesOpensAgentToolsOnThatTab() {
        let a = app("n6.context")
        a.sessionMenu(refs[0]).first { $0.id == "context" }?.run()
        XCTAssertEqual(a.agentTools?.tab, .context)
    }
}

@MainActor
final class N6ProblemTests: XCTestCase {
    func testTerminalProblemsShowUnderTheirFolderAndClearReachesTheScanner() {
        let d = UserDefaults(suiteName: "n6.problems")!
        d.removePersistentDomain(forName: "n6.problems")
        let a = AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
        a.wireTermProblems()
        a.terminals.problemScan.publish([TerminalProblem(file: "/w/a.ts", line: 3, col: 1, message: "token=ghp_abcdefghijklmnopqrstuvwxyz012345", severity: "error")])
        XCTAssertEqual(a.run.problemItems(under: "/w").map(\.line), [3])
        XCTAssertFalse(a.run.problemItems(under: "/w")[0].message.contains("ghp_abcdefghijklmnopqrstuvwxyz012345"))
        XCTAssertTrue(a.run.problemItems(under: "/other").isEmpty)
        a.run.clearProblems(under: "/w")
        XCTAssertTrue(a.run.problemItems(under: "/w").isEmpty)
    }
}

private final class NotifyFeed: Sendable {
    private let lines = Mutex<[String]>([])
    func add(_ text: String) { lines.withLock { $0.append(text) } }
    var sent: [String] { lines.withLock { $0 } }
}

private struct NotifySource: SessionSource {
    let label = "notify"
    let feed: NotifyFeed
    let value: JSONValue
    func updates() -> AsyncStream<SourceUpdate> {
        AsyncStream { c in
            var e = CoreEntities()
            e.notify = value
            c.yield(.state(.live))
            c.yield(.entities(e))
            c.finish()
        }
    }
    func send(_ text: String) async { feed.add(text) }
}

@MainActor
final class N6NotifyTests: XCTestCase {
    private func settingsValue(_ text: String) -> JSONValue {
        JSONValue.parse(text) ?? .null
    }

    func testCoreSettingsReachThePrefsAndGiveNoPatchBack() async {
        let value = settingsValue(#"{"toast":"off","kinds":{"done":false,"waiting":true},"quiet":{"enabled":true,"from":"23:00","to":"06:30"},"stuckMinutes":15,"idleMinutes":30}"#)
        let feed = NotifyFeed()
        let suite = "n6.notify"
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        let a = AppModel(monitor: MonitorStore(source: NotifySource(feed: feed, value: value)), theme: ThemeStore(defaults: d), defaults: d)
        a.syncNotifyPrefs()
        a.monitor.start()
        for _ in 0..<2000 where a.monitor.state.notify == nil { await Task.yield() }
        a.mirrorNotifyPrefs()
        a.syncNotifyPrefs()
        for _ in 0..<200 { await Task.yield() }
        let p = a.settings.prefs
        XCTAssertFalse(p.flag("toast"))
        XCTAssertFalse(p.flag("toastDone"))
        XCTAssertTrue(p.flag("toastWaiting"))
        XCTAssertTrue(p.flag("quiet"))
        XCTAssertEqual([p.time("quietFrom"), p.time("quietTo")], ["23:00", "06:30"])
        XCTAssertEqual([p.count("stuck"), p.count("idle")], [15, 30])
        XCTAssertTrue(feed.sent.filter { $0.contains("notify.update") }.isEmpty)
        let before = p.notifyPatch
        p.mirrorNotify(settingsValue(#"{"toast":"unsupported","kinds":null,"stuckMinutes":7}"#))
        XCTAssertEqual(p.notifyPatch, before)
        p.setFlag("toastDone", true)
        for _ in 0..<2000 where !feed.sent.contains(where: { $0.contains("notify.update") }) { await Task.yield() }
        XCTAssertEqual(feed.sent.filter { $0.contains("notify.update") }.count, 1)
    }
}

@MainActor
final class N6SwitchTests: XCTestCase {
    private func prefs(_ suite: String) -> SettingsPrefStore {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return SettingsPrefStore(defaults: d)
    }

    private func input(_ id: String, _ status: SessionStatus) -> NotifyInput {
        let t = TerminalSession(id: id, title: "T", cwd: "/w", status: status, waitingFor: status == .waiting ? "question" : nil)
        return NotifyInput(session: SessionRef(id: id), project: "/w", terminal: t)
    }

    func testAppColumnBlocksOnlyItsKind() {
        let p = prefs("n6.app")
        XCTAssertTrue(p.allowsInApp("waiting"))
        p.setFlag("notifyWaiting", false)
        XCTAssertFalse(p.allowsInApp("waiting"))
        XCTAssertFalse(p.allowsInApp("security"))
        XCTAssertTrue(p.allowsInApp("done"))
        XCTAssertTrue(p.allowsInApp("error"))
    }

    func testChimeFollowsSoundAndQuietHours() {
        let p = prefs("n6.sound")
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = TimeZone(identifier: "UTC")!
        let night = Date(timeIntervalSince1970: 23 * 3600 + 1800)
        let day = Date(timeIntervalSince1970: 12 * 3600)
        XCTAssertFalse(p.chimes(at: day, calendar: cal))
        p.setFlag("sound", true)
        XCTAssertTrue(p.chimes(at: night, calendar: cal))
        p.setFlag("quiet", true)
        XCTAssertFalse(p.chimes(at: night, calendar: cal))
        XCTAssertTrue(p.chimes(at: day, calendar: cal))
    }

    func testWaitingChimesEvenWhileTheAppIsInFront() {
        var count = 0
        let n = Notifier(poster: RecordingPoster(), appActive: { true })
        n.chime = { count += 1 }
        n.observe([input("a", .working)])
        XCTAssertEqual(count, 0)
        XCTAssertTrue(n.observe([input("a", .waiting)]).isEmpty)
        XCTAssertEqual(count, 1)
        n.observe([input("a", .waiting)])
        XCTAssertEqual(count, 1)
    }

    func testDeadSwitchesLeaveSettingsButKeepTheirValues() {
        let dead = ["fileIcons", "dust", "foldMerged", "devPreviewAutoOpen", "costWarn"]
        for id in dead {
            XCTAssertNotNil(PrefDefs.def(id), id)
        }
        let shown = Set(SettingsRegistry.index.map(\.id))
        XCTAssertTrue(shown.isDisjoint(with: dead))
        XCTAssertTrue(shown.isSuperset(of: ["shellDone", "agentShim", "contextWarn", "budget"]))
        XCTAssertEqual(PrefDefs.notifyKinds.filter { $0.app != nil }.map(\.kind), ["waiting", "done", "stuck", "loop", "context", "limit"])
        let p = prefs("n6.dead")
        p.setFlag("dust", true)
        XCTAssertTrue(p.flag("dust"))
    }
}

@MainActor
final class N6DropTests: XCTestCase {
    private func choice(_ id: String) -> AgentChoice {
        AgentChoice(id: id, title: id, project: "p", status: nil)
    }

    func testResolvePrefersTheFocusedPaneAndAsksOtherwise() {
        XCTAssertEqual(AgentChoiceResolve.of([], focused: nil), .none)
        XCTAssertEqual(AgentChoiceResolve.of([choice("a")], focused: "z"), .one("a"))
        XCTAssertEqual(AgentChoiceResolve.of([choice("a"), choice("b")], focused: "b"), .one("b"))
        XCTAssertEqual(AgentChoiceResolve.of([choice("a"), choice("b")], focused: "z"), .ask)
    }

    func testChoiceMovesAroundAndPicksOnce() {
        var picked: [String] = []
        let m = AgentChoiceModel(choices: [choice("a"), choice("b")]) { picked.append($0) }
        m.move(-1)
        XCTAssertEqual(m.selected, 1)
        m.chooseSelected()
        m.choose(7)
        XCTAssertEqual(picked, ["b"])
    }
}
