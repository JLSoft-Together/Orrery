import Synchronization
import XCTest
import OrreryUI
import FeatureNotify
import FeatureSettings
import FeatureWorkspace
@testable import FeatureTerminal
@testable import OrreryBridge
@testable import Router

private final class LiveFeed: Sendable {
    let stream: AsyncStream<SourceUpdate>
    let push: AsyncStream<SourceUpdate>.Continuation
    private let lines = Mutex<[String]>([])

    init() {
        (stream, push) = AsyncStream<SourceUpdate>.makeStream()
        push.yield(.state(.live))
    }

    func add(_ text: String) { lines.withLock { $0.append(text) } }
    var sent: [String] { lines.withLock { $0 } }
}

private struct LiveSource: SessionSource {
    let label = "live"
    let feed: LiveFeed
    func updates() -> AsyncStream<SourceUpdate> { feed.stream }
    func send(_ text: String) async { feed.add(text) }
}

@MainActor
final class AlertsTests: XCTestCase {
    private final class Box {
        var posted: [CoreNotice] = []
        var active = false
    }

    private let noon = Calendar.current.date(bySettingHour: 12, minute: 0, second: 0, of: Date())!
    private let night = Calendar.current.date(bySettingHour: 23, minute: 30, second: 0, of: Date())!

    private func make(_ suite: String, feed: LiveFeed = LiveFeed()) -> (AppModel, Box, UserDefaults) {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        let a = AppModel(monitor: MonitorStore(source: LiveSource(feed: feed)), theme: ThemeStore(defaults: d), defaults: d)
        a.workspace.layout = WorkspaceLayout()
        let box = Box()
        a.alerts.post = { box.posted.append($0) }
        a.alerts.appActive = { box.active }
        a.alerts.shellTitle = { "\($0.exitCode) \($0.command)" }
        a.wireAlerts()
        return (a, box, d)
    }

    private func settle(_ done: () -> Bool = { false }) async {
        for _ in 0..<400 where !done() { await Task.yield() }
    }

    private func push(_ feed: LiveFeed, _ a: AppModel, tokens: Int?, id: String = "s1") async {
        var e = CoreEntities()
        e.terminals = [.object(["id": .string(id), "title": .string("Fix login"), "cwd": .string("/w/app"), "status": .string("working")])]
        var agent: [String: JSONValue] = ["id": .string("\(id):main"), "terminalId": .string(id), "role": .string("main"), "status": .string("working")]
        if let tokens { agent["contextTokens"] = .number(Double(tokens)) }
        e.agents = [.object(agent)]
        feed.push.yield(.entities(e))
        for _ in 0..<4000 where a.monitor.state.agents(of: id).first.map({ $0.contextTokens != tokens }) ?? true { await Task.yield() }
        XCTAssertEqual(a.monitor.state.agents(of: id).first?.contextTokens, tokens)
    }

    private func command(_ text: String = "cargo test", seconds: UInt64 = 60, code: Int = 0, trusted: Bool = true, at: UInt64 = 10) -> HubCommand {
        HubCommand(id: at, trusted: trusted, command: text, exitCode: code, elapsedMs: seconds * 1000, endedAt: at, line: 1)
    }

    private func usage(_ cost: Double, day: String = "2026-12-23", unpriced: Bool = false) -> CoreUsage {
        var u = CoreUsage(
            startDay: day, selectedDay: nil, heroTotal: 0, dailyAverage: nil, todayCost: cost, todayVolume: 0,
            total: CoreUsageRow(id: "total", messages: 0, input: 0, output: 0, cacheRead: 0, cacheWrite: 0, cost: 0), models: [], projects: []
        )
        u.todayUnpriced = unpriced
        u.detail.daily = [CoreUsageDay(day: day, input: 0, output: 0, cacheWrite: 0, cacheRead: 0, total: 0)]
        return u
    }

    func testContextWarnFiresOncePerCrossingAndNotForAnOldOne() async {
        let feed = LiveFeed()
        let (a, box, _) = make("c3.ctx", feed: feed)
        a.monitor.start()
        await push(feed, a, tokens: 600_000)
        a.observeAlerts(now: noon)
        XCTAssertTrue(box.posted.isEmpty)
        await push(feed, a, tokens: 90_000)
        a.observeAlerts(now: noon)
        await push(feed, a, tokens: 512_345)
        a.observeAlerts(now: noon)
        a.observeAlerts(now: noon)
        XCTAssertEqual(box.posted.count, 1)
        XCTAssertEqual(box.posted.first?.title, L.f("c3.ctx.title", "Fix login"))
        XCTAssertTrue(box.posted.first?.body.contains("512") == true)
        XCTAssertEqual(box.posted.first?.link.flatMap(AlertLink.init), .session("s1"))
        await push(feed, a, tokens: nil)
        a.observeAlerts(now: noon)
        await push(feed, a, tokens: 520_000)
        a.observeAlerts(now: noon)
        XCTAssertEqual(box.posted.count, 1)
    }

    func testContextWarnHonoursItsSwitchTheMasterSwitchQuietHoursAndOff() async {
        let cases: [(String, @MainActor (AppModel) -> Void, Bool)] = [
            ("kind", { $0.settings.prefs.setFlag("notifyContext", false) }, false),
            ("master", { $0.settings.notifications = false }, false),
            ("quiet", { $0.settings.prefs.setFlag("quiet", true) }, false),
            ("off", { $0.settings.prefs.setCount("contextWarn", 0) }, false),
            ("on", { _ in }, true),
        ]
        for (name, change, fires) in cases {
            let feed = LiveFeed()
            let (a, box, _) = make("c3.ctx.\(name)", feed: feed)
            change(a)
            a.monitor.start()
            await push(feed, a, tokens: 1000)
            a.observeAlerts(now: night)
            await push(feed, a, tokens: 700_000)
            a.observeAlerts(now: night)
            XCTAssertEqual(box.posted.count, fires ? 1 : 0, name)
        }
    }

    func testContextTrackerIsSilentWhenTheThresholdChanges() {
        var t = ContextWarnTracker()
        XCTAssertEqual(t.crossed([(id: "a", tokens: 150)], threshold: 500), [])
        XCTAssertEqual(t.crossed([(id: "a", tokens: 150)], threshold: 100), [])
        XCTAssertEqual(t.crossed([(id: "a", tokens: 50)], threshold: 100), [])
        XCTAssertEqual(t.crossed([(id: "a", tokens: 100)], threshold: 100), ["a"])
    }

    func testBudgetFiresOnceAt80AndOnceAt100AndSurvivesARelaunch() {
        let (a, box, d) = make("c3.budget")
        a.settings.prefs.setCount("budget", 10)
        a.observeBudget(usage(7.9), now: noon)
        XCTAssertTrue(box.posted.isEmpty)
        a.observeBudget(usage(8), now: noon)
        a.observeBudget(usage(9.5), now: noon)
        XCTAssertEqual(box.posted.map(\.title), [L.f("c3.budget.title", 80)])
        a.observeBudget(usage(10.2, unpriced: true), now: noon)
        a.observeBudget(usage(12), now: noon)
        XCTAssertEqual(box.posted.map(\.title), [L.f("c3.budget.title", 80), L.f("c3.budget.title", 100)])
        XCTAssertEqual(box.posted.last?.body, L.f("c3.budget.bodyMin", MonitorAttention.usd(10.2), 10))
        var reborn = BudgetTracker(mark: d.string(forKey: BudgetTracker.key))
        XCTAssertNil(reborn.crossed(day: "2026-12-23", cost: 12, limit: 10))
        XCTAssertEqual(reborn.crossed(day: "2026-12-24", cost: 12, limit: 10), 100)
    }

    func testBudgetIsSilentWhenOffQuietOrMuted() {
        let (off, offBox, _) = make("c3.budget.off")
        off.observeBudget(usage(500), now: noon)
        XCTAssertTrue(offBox.posted.isEmpty)
        let (quiet, quietBox, _) = make("c3.budget.quiet")
        quiet.settings.prefs.setCount("budget", 10)
        quiet.settings.prefs.setFlag("quiet", true)
        quiet.observeBudget(usage(50), now: night)
        XCTAssertTrue(quietBox.posted.isEmpty)
        let (muted, mutedBox, _) = make("c3.budget.muted")
        muted.settings.prefs.setCount("budget", 10)
        muted.settings.notifications = false
        muted.observeBudget(usage(50), now: noon)
        XCTAssertTrue(mutedBox.posted.isEmpty)
    }

    func testALongShellCommandIsReportedWithTheTabToOpen() async throws {
        let (a, box, _) = make("c3.shell")
        a.newShell()
        let tab = try XCTUnwrap(a.workspace.focusedTab)
        a.shellFinished(tabId: tab.id, [command(code: 101)], now: noon)
        await settle { !box.posted.isEmpty }
        XCTAssertEqual(box.posted.map(\.title), ["101 cargo test"])
        a.newShell()
        a.page = .usage
        let link = try XCTUnwrap(box.posted.first?.link.flatMap(AlertLink.init))
        XCTAssertTrue(a.openAlert(link))
        XCTAssertEqual(a.workspace.focusedTab?.id, tab.id)
        XCTAssertEqual(a.page, .workspace)
        XCTAssertFalse(a.openAlert(.tab("gone")))
    }

    func testShellCommandsThatMustStaySilent() async throws {
        let (a, box, _) = make("c3.shell.silent")
        a.newShell()
        let id = try XCTUnwrap(a.workspace.focusedTab?.id)
        a.shellFinished(tabId: id, [command(trusted: false)], now: noon)
        a.shellFinished(tabId: id, [command(seconds: 9)], now: noon)
        a.shellFinished(tabId: id, [command("  ")], now: noon)
        a.settings.prefs.setCount("shellDoneSeconds", 300)
        a.shellFinished(tabId: id, [command()], now: noon)
        a.settings.prefs.setCount("shellDoneSeconds", 10)
        box.active = true
        a.shellFinished(tabId: id, [command()], now: noon)
        box.active = false
        a.settings.prefs.setFlag("quiet", true)
        a.shellFinished(tabId: id, [command()], now: night)
        await settle()
        a.settings.prefs.setFlag("quiet", false)
        a.settings.prefs.setFlag("shellDone", false)
        a.shellFinished(tabId: id, [command()], now: noon)
        await settle()
        XCTAssertTrue(box.posted.isEmpty)
        XCTAssertNil(a.toast)
    }

    func testAHiddenPaneInTheActiveAppGetsAToastInsteadOfASystemNotification() async throws {
        let (a, box, _) = make("c3.shell.active")
        a.newShell()
        let id = try XCTUnwrap(a.workspace.focusedTab?.id)
        box.active = true
        XCTAssertTrue(a.paneInView(id))
        a.page = .usage
        XCTAssertFalse(a.paneInView(id))
        a.shellFinished(tabId: id, [command()], now: noon)
        await settle { a.toast != nil }
        XCTAssertEqual(a.toast?.title, "0 cargo test")
        XCTAssertTrue(box.posted.isEmpty)
        a.toast?.action?()
        XCTAssertEqual(a.page, .workspace)
    }

    func testTheRegistryReportsEachFinishedCommandOnceAndSkipsOldOnes() {
        let r = TerminalRegistry()
        var got: [UInt64] = []
        r.onFinished = { _, commands in got += commands.map(\.id) }
        r.finishedSeen["t"] = 100
        r.forwardFinished("t", [command(at: 90), command(at: 100)])
        XCTAssertTrue(got.isEmpty)
        r.forwardFinished("t", [command(at: 101)])
        r.forwardFinished("t", [command(at: 101)])
        r.forwardFinished("t", [command(at: 101), command(at: 105)])
        XCTAssertEqual(got, [101, 105])
    }

    func testTheTestButtonAsksTheCoreForANoticeAndSaysWhenItCannot() async {
        let feed = LiveFeed()
        let (a, _, _) = make("c4.test", feed: feed)
        a.settings.sendNotifyTest()
        XCTAssertEqual(a.settings.channels.error, .offline)
        a.monitor.start()
        await settle { !a.monitor.isStale }
        a.settings.sendNotifyTest()
        await settle { feed.sent.contains { $0.contains("notify.test") } }
        XCTAssertEqual(feed.sent.filter { $0.contains("notify.test") }, [#"{"type":"notify.test"}"#])
        XCTAssertNil(a.settings.channels.error)
        XCTAssertEqual(a.settings.channels.noteKey, "set.done")
    }

    func testADiskAlertOpensTheDiskPage() {
        let (a, _, _) = make("c4.disk")
        XCTAssertTrue(a.openAlert(.disk))
        XCTAssertEqual(a.page, .disk)
    }

    func testPresenceTellsTheCoreWhenTheAppIsInFrontAndItsLanguage() async {
        let feed = LiveFeed()
        let (a, box, _) = make("c3.presence", feed: feed)
        a.syncPresence()
        a.monitor.start()
        await settle { !a.monitor.isStale }
        box.active = true
        a.appBecameActive()
        await settle { feed.sent.contains { $0.contains("client.presence") } }
        let first = feed.sent.filter { $0.contains("client.presence") }
        XCTAssertEqual(first, [#"{"attentive":true,"locale":"\#(HostL10n.localeCode)","type":"client.presence"}"#])
        box.active = false
        a.appResigned()
        await settle { feed.sent.filter { $0.contains("client.presence") }.count == 2 }
        XCTAssertTrue(feed.sent.contains { $0.contains(#""attentive":false"#) })
    }
}
