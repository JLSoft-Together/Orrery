import XCTest
import OrreryBridge
@testable import FeatureSettings

@MainActor
final class SetupAccountsTests: XCTestCase {
    private let list = "ccm:accounts-list"

    private func login(_ state: String, _ id: String, reason: String? = nil) -> JSONValue {
        var o: [String: JSONValue] = ["provider": .string("claude"), "id": .string(id), "state": .string(state)]
        if let reason { o["reason"] = .string(reason) }
        return .object(o)
    }

    func testAddWaitsThenEventSettlesAndRefetches() async {
        let r = await SetupRig(["ccm:accounts-add": .object(["id": .string("n1")])], page: .agents)
        let acc = r.model.accounts
        await acc.add("claude")
        XCTAssertEqual(r.ch.args("ccm:accounts-add"), [[.string("claude")]])
        XCTAssertEqual(acc.logins["claude"], AccountLogin(id: "n1", phase: .waiting))
        await acc.add("claude")
        XCTAssertEqual(r.ch.args("ccm:accounts-add").count, 1)
        let before = r.ch.fake.called(list)
        r.emit("ccm:accounts-login", login("done", "n1"))
        XCTAssertEqual(acc.logins["claude"]?.phase, .done)
        await r.until { r.ch.fake.called(self.list) == before + 1 }
    }

    func testAddNullIsAnError() async {
        let r = await SetupRig(["ccm:accounts-add": .null], page: .agents)
        await r.model.accounts.add("codex")
        XCTAssertEqual(r.model.accounts.desk.note, SetupNote("m4.acc.err.start"))
        XCTAssertNil(r.model.accounts.logins["codex"])
    }

    func testEventBeforeReplyIsNotRolledBack() async {
        let r = await SetupRig(page: .agents)
        let acc = r.model.accounts
        r.ch.hold("ccm:accounts-add")
        let t = Task { await acc.add("claude") }
        await r.until { r.ch.pending("ccm:accounts-add") == 1 }
        r.emit("ccm:accounts-login", login("failed", "n1", reason: "exit"))
        r.ch.release("ccm:accounts-add", .success(.object(["id": .string("n1")])))
        await t.value
        XCTAssertEqual(acc.logins["claude"]?.key, "m4.acc.login.exit")
    }

    func testReloginCancelAndStaleEvent() async {
        let r = await SetupRig(["ccm:accounts-relogin": okReply, "ccm:accounts-cancel": okReply], page: .agents)
        let acc = r.model.accounts
        await acc.relogin("claude", "c2")
        XCTAssertTrue(acc.waiting("claude"))
        r.emit("ccm:accounts-login", login("failed", "old"))
        XCTAssertEqual(acc.logins["claude"]?.id, "c2")
        await acc.cancelLogin("claude")
        XCTAssertEqual(r.ch.args("ccm:accounts-cancel"), [[.string("claude"), .string("c2")]])
        XCTAssertEqual(acc.logins["claude"]?.phase, .cancelled)
        r.ch.fake.set("ccm:accounts-relogin", failReply("nobinary"))
        await acc.relogin("claude", "c2")
        XCTAssertEqual(acc.desk.note?.key, "m4.acc.err.nobinary")
        XCTAssertFalse(acc.waiting("claude"))
    }

    func testDuplicateDropsTheEmail() {
        let e = AccountLogin.event(login("duplicate", "x", reason: "me@example.com"))
        XCTAssertEqual(e?.login.phase, .duplicate)
        XCTAssertNil(e?.login.reason)
    }

    func testRemoveAsksOnceAndSendsInUse() async {
        let r = await SetupRig(["ccm:accounts-remove": okReply], page: .agents)
        let acc = r.model.accounts
        acc.inUse = { $0 == "claude" ? ["c1"] : [] }
        acc.askRemove("claude", "system")
        XCTAssertNil(acc.removing)
        acc.askRemove("claude", "c2")
        XCTAssertEqual(r.ch.fake.called("ccm:accounts-remove"), 0)
        await acc.confirmRemove()
        XCTAssertEqual(r.ch.args("ccm:accounts-remove"), [[.string("claude"), .string("c2"), .array([.string("c1")])]])
        XCTAssertEqual(acc.desk.note, SetupNote("m4.acc.removed", ok: true))
        await acc.confirmRemove()
        XCTAssertEqual(r.ch.fake.called("ccm:accounts-remove"), 1)
    }

    func testRemoveStopsWhenTheAccountGotPicked() async {
        let r = await SetupRig(["ccm:accounts-remove": okReply], page: .agents)
        let acc = r.model.accounts
        acc.askRemove("claude", "c2")
        r.model.channels.put(list, .object(["claude": .object(["pick": .string("c2"), "list": .array([
            .object(["id": .string("c2"), "loggedIn": .bool(true)]),
        ])])]))
        await acc.confirmRemove()
        XCTAssertEqual(r.ch.fake.called("ccm:accounts-remove"), 0)
        XCTAssertEqual(acc.desk.note?.key, "m4.acc.err.changed")
    }

    func testPickAndBusyError() async {
        let r = await SetupRig(["ccm:accounts-pick": okReply, "ccm:accounts-remove": failReply("busy")], page: .agents)
        let acc = r.model.accounts
        var order: [String] = []
        acc.willPick = { order.append("will") }
        acc.onChanged = { order.append("changed") }
        await acc.pick("claude", "c1")
        XCTAssertEqual(order, ["will", "changed"])
        acc.askRemove("claude", "c2")
        await acc.confirmRemove()
        XCTAssertEqual(acc.desk.note?.key, "m4.acc.err.busy")
    }

    func testChangedEventOnlyRefetchesALoadedList() async {
        let r = await SetupRig(page: .general)
        r.emit("ccm:accounts-changed", .object([:]))
        try? await Task.sleep(for: .milliseconds(20))
        XCTAssertEqual(r.ch.fake.called(list), 0)
        await r.model.channels.fetch(list)
        r.emit("ccm:accounts-changed", .object([:]))
        await r.until { r.ch.fake.called(self.list) == 2 }
    }

    func testExpiryAndPlanComeThrough() {
        let now = Date(timeIntervalSince1970: 1_000_000)
        let v: JSONValue = .object(["claude": .object(["pick": .string("system"), "list": .array([
            .object(["id": .string("a"), "loggedIn": .bool(true), "plan": .string("max"), "loginExpiresAt": .number(1_000_000_000 + 7_200_000)]),
        ])])])
        let row = AccountBlock.list(v, now: now).first?.rows.first { $0.id == "a" }
        XCTAssertEqual(row?.plan, "max")
        XCTAssertEqual(row?.expiry, AccountExpiry(unit: "h", value: 2))
    }

    func testLateListReplyNeverOverwritesNewerData() async {
        let r = await SetupRig(page: .agents)
        r.ch.hold(list)
        let t = Task { await r.model.channels.fetch(self.list) }
        await r.until { r.ch.pending(self.list) == 1 }
        r.model.channels.put(list, .string("new"))
        r.ch.release(list, .success(.string("old")))
        await t.value
        XCTAssertEqual(r.model.channels.value(list), .string("new"))
    }

    func testGitHubTokenLeavesTheModelOnSubmit() async {
        let secret = "fake-token-value-123"
        let r = await SetupRig(page: .connect)
        let gh = r.model.github
        r.ch.hold("ccm:gh-account-add")
        gh.token = "  \(secret) "
        let t = Task { await gh.add() }
        await r.until { r.ch.pending("ccm:gh-account-add") == 1 }
        XCTAssertEqual(gh.token, "")
        XCTAssertFalse(r.dump().contains(secret))
        r.ch.release("ccm:gh-account-add", .success(failReply("failed", "bad \(secret) here")))
        await t.value
        XCTAssertEqual(r.ch.args("ccm:gh-account-add"), [[.string(secret)]])
        XCTAssertEqual(gh.desk.note?.key, "m4.gh.err.failed")
        XCTAssertFalse(gh.desk.note?.detail?.contains(secret) ?? true)
        XCTAssertFalse(r.dump().contains(secret))
    }

    func testGitHubEmptyErrorsDefaultAndCoreOwnsTheRemoveConfirm() async {
        let two: JSONValue = .object(["ok": .bool(true), "accounts": .array([
            .object(["id": .string("g2"), "login": .string("two"), "isDefault": .bool(true)]),
        ])])
        let r = await SetupRig(["ccm:gh-account-default": two, "ccm:gh-account-remove": failReply("cancelled")], page: .connect)
        let gh = r.model.github
        await gh.add()
        XCTAssertEqual(gh.desk.note?.key, "m4.err.empty")
        XCTAssertEqual(r.ch.fake.called("ccm:gh-account-add"), 0)
        await gh.makeDefault("g2")
        XCTAssertEqual(gh.rows.map(\.id), ["g2"])
        await gh.remove("g2")
        XCTAssertNil(gh.desk.note)
        XCTAssertEqual(gh.rows.map(\.id), ["g2"])
        r.ch.fake.set("ccm:gh-account-remove", failReply("not-found"))
        await gh.remove("g2")
        XCTAssertEqual(gh.desk.note?.key, "m4.gh.err.notFound")
    }

    func testLeavingClearsTokenAndDropsTheLateReply() async {
        let r = await SetupRig(page: .connect)
        let gh = r.model.github
        r.ch.hold("ccm:gh-account-add")
        gh.token = "fake-token-1"
        let t = Task { await gh.add() }
        await r.until { r.ch.pending("ccm:gh-account-add") == 1 }
        gh.token = "typed again"
        let before = r.ch.fake.called("ccm:gh-accounts")
        r.model.page = .general
        XCTAssertEqual(gh.token, "")
        r.ch.release("ccm:gh-account-add", .success(.object(["ok": .bool(true), "accounts": .array([])])))
        await t.value
        XCTAssertNil(gh.desk.note)
        XCTAssertEqual(gh.rows.count, 1)
        await r.until { r.ch.fake.called("ccm:gh-accounts") == before + 1 }
    }
}
