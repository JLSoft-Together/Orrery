import XCTest
@testable import OrreryBridge
@testable import FeatureLaunch

@MainActor
final class LaunchAccountsTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "acc-\(UUID().uuidString)")! }

    func machines(local: Bool = true) -> [LaunchMachine] {
        let info = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        return [LaunchMachine(info: info, sessionCount: 0, projects: [LaunchProject(path: "/w/a", name: "a")])]
    }

    func reply() -> JSONValue {
        JSONValue.parse("""
        {"claude":{"pick":"a1","list":[
          {"id":"a1","email":"one@x.com","loggedIn":true},
          {"id":"a2","email":"two@x.com","loggedIn":true},
          {"id":"a3","email":"out@x.com","loggedIn":false}]},
         "codex":{"pick":"c1","list":[{"id":"c1","loggedIn":true}]}}
        """)!
    }

    func model(pick: @escaping @MainActor (String, String) async -> Bool = { _, _ in true }) -> NewSessionModel {
        let parsed = LaunchAccounts.parse(reply())
        let hooks = LaunchHooks(accounts: { parsed }, pickAccount: pick)
        return NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: defaults(), hooks: hooks)
    }

    func testParseKeepsLoggedInAndPicks() {
        let a = LaunchAccounts.parse(reply())
        XCTAssertEqual(a.choices["claude"]?.map(\.id), ["a1", "a2"])
        XCTAssertEqual(a.choices["claude"]?.first?.label, "one@x.com")
        XCTAssertEqual(a.choices["codex"]?.first?.label, "c1")
        XCTAssertEqual(a.picks["claude"], "a1")
    }

    func testChipsShowOnlyWithMoreThanOneAccount() async {
        let m = model()
        XCTAssertFalse(m.showAccounts)
        await m.loadAccounts()
        m.agent = .claude
        XCTAssertTrue(m.showAccounts)
        XCTAssertEqual(m.accountNow, "a1")
        m.agent = .codex
        XCTAssertFalse(m.showAccounts)
        m.agent = .shell
        XCTAssertFalse(m.showAccounts)
    }

    func testSetAccountIgnoresUnknownAndResetsOnAgentChange() async {
        let m = model()
        await m.loadAccounts()
        m.agent = .claude
        m.setAccount("zzz")
        XCTAssertEqual(m.accountNow, "a1")
        m.setAccount("a2")
        XCTAssertEqual(m.accountNow, "a2")
        m.agent = .codex
        m.agent = .claude
        XCTAssertEqual(m.accountNow, "a1")
    }

    func testPrepareSkipsPickWhenAccountUnchanged() async {
        var calls = 0
        let m = model { _, _ in calls += 1; return true }
        await m.loadAccounts()
        m.agent = .claude
        m.setAccount("a1")
        let r = await m.prepare()
        XCTAssertNotNil(r)
        XCTAssertEqual(calls, 0)
    }

    func testPrepareSwitchesAccountBeforeLaunch() async {
        var picked: [String] = []
        let m = model { p, id in picked.append("\(p):\(id)"); return true }
        await m.loadAccounts()
        m.agent = .claude
        m.setAccount("a2")
        let r = await m.prepare()
        XCTAssertNotNil(r)
        XCTAssertEqual(picked, ["claude:a2"])
        XCTAssertEqual(m.accounts.picks["claude"], "a2")
    }

    func testPickFailureBlocksLaunchAndShowsError() async {
        let m = model { _, _ in false }
        await m.loadAccounts()
        m.agent = .claude
        m.setAccount("a2")
        let r = await m.prepare()
        XCTAssertNil(r)
        XCTAssertNotNil(m.error)
        XCTAssertFalse(m.creating)
        XCTAssertEqual(m.accounts.picks["claude"], "a1")
    }

    func testWorktreeFailureRevertsPick() async {
        var picked: [String] = []
        let parsed = LaunchAccounts.parse(reply())
        let hooks = LaunchHooks(accounts: { parsed }, pickAccount: { p, id in picked.append("\(p):\(id)"); return true })
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: defaults(), git: FailingWorktreeGit(error: .rejected("fatal")), hooks: hooks)
        await m.loadAccounts()
        m.agent = .claude
        m.setAccount("a2")
        m.worktree = true
        m.worktreeName = "feat/x"
        let r = await m.prepare()
        XCTAssertNil(r)
        XCTAssertEqual(picked, ["claude:a2", "claude:a1"])
        XCTAssertEqual(m.accounts.picks["claude"], "a1")
        XCTAssertFalse(m.creating)
    }

    func testAutoAccountSkipsPick() async {
        var calls = 0
        let m = model { _, _ in calls += 1; return true }
        await m.loadAccounts()
        m.agent = .claude
        m.setAccount("auto")
        let r = await m.prepare()
        XCTAssertNotNil(r)
        XCTAssertEqual(calls, 0)
    }

    func testDoubleCreateBlockedWhilePreparing() async {
        var calls = 0
        let m = model { _, _ in calls += 1; await Task.yield(); return true }
        await m.loadAccounts()
        m.agent = .claude
        m.setAccount("a2")
        async let first = m.prepare()
        await Task.yield()
        XCTAssertTrue(m.creating)
        let second = await m.prepare()
        XCTAssertNil(second)
        let r = await first
        XCTAssertNotNil(r)
        XCTAssertEqual(calls, 1)
        XCTAssertFalse(m.creating)
    }

    func testFailureDetection() {
        XCTAssertTrue(LaunchAccounts.isFailure(.success(JSONValue.parse(#"{"ok":false}"#)!)))
        XCTAssertFalse(LaunchAccounts.isFailure(.success(JSONValue.parse(#"{"ok":true}"#)!)))
        XCTAssertTrue(LaunchAccounts.isFailure(.failure(.offline)))
    }
}
