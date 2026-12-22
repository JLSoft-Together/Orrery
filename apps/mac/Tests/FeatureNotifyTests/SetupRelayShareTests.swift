import XCTest
import OrreryBridge
@testable import FeatureSettings

@MainActor
final class SetupRelayShareTests: XCTestCase {
    private let t0 = 1_765_800_000.0
    private let guest = "ccm:remote-guest"
    private let relay = "ccm:remote-relay-status"
    private let token = "ccm:remote-relay-token"
    private let deploy = "ccm:remote-relay-deploy"
    private let remove = "ccm:remote-relay-remove"
    private let secret = "FAKE-TOKEN-FOR-TEST-ONLY"
    private let url = "https://relay.invalid/app/g#FAKE-CODE"

    private func link(_ id: String, used: Bool = false, live: Bool = false) -> JSONValue {
        .object(["id": .string(id), "panes": .array([.string("k1")]), "exp": .number(t0 + 1800), "used": .bool(used), "live": .bool(live)])
    }

    private func guestReply(_ links: [JSONValue], created: String? = nil) -> JSONValue {
        var o: [String: JSONValue] = ["ok": .bool(true), "links": .array(links)]
        if let created {
            o["id"] = .string(created)
            o["url"] = .string(url)
            o["exp"] = .number(t0 + 1800)
        }
        return .object(o)
    }

    private func relayStatus(_ state: String) -> JSONValue {
        .object(["state": .string(state), "updateAvailable": .bool(false), "hasToken": .bool(false)])
    }

    private func rig(_ extra: [String: JSONValue] = [:]) async -> SetupRig {
        let base: [String: JSONValue] = [
            "ccm:remote-status": .object(["enabled": .bool(true), "running": .bool(true), "relay": .string("online"), "relayRegistered": .bool(true), "devices": .array([])]),
            relay: relayStatus("ready"),
            guest: guestReply([]),
            remove: okReply,
        ]
        let r = await SetupRig(base.merging(extra) { _, b in b }, page: .connect)
        r.model.remote.now = { [t0] in Date(timeIntervalSince1970: t0) }
        r.model.remote.sharePanes = { [SharePane(key: "k1", agent: "claude", title: "demo"), SharePane(key: "k2", agent: "codex", title: "")] }
        return r
    }

    private func makeLink(_ r: SetupRig) async {
        r.ch.fake.set(guest, guestReply([link("g1")], created: "g1"))
        r.model.remote.toggleShare("k1")
        r.model.remote.askShare()
        await r.model.remote.confirm()
    }

    func testShareNeedsOneConfirmAndCancelSendsNothing() async {
        let r = await rig()
        let remote = r.model.remote
        let before = r.ch.args(guest).count
        remote.toggleShare("k1")
        remote.askShare()
        XCTAssertEqual(remote.asking, .share(keys: ["k1"], names: ["claude, demo"], ttl: 1800))
        remote.dropAsk()
        await remote.confirm()
        XCTAssertEqual(r.ch.args(guest).count, before)
        XCTAssertNil(remote.created)
    }

    func testShareRefusesBadTtlAndEmptyPick() async {
        let r = await rig()
        let remote = r.model.remote
        remote.askShare()
        XCTAssertNil(remote.asking)
        XCTAssertEqual(remote.desk.note?.key, "m4b.share.err.pick")
        remote.toggleShare("k1")
        for ttl in [0, 1799, 86_401] {
            remote.shareTTL = ttl
            remote.askShare()
            XCTAssertNil(remote.asking, "\(ttl)")
            XCTAssertEqual(remote.desk.note?.key, "m4b.share.err.ttl")
        }
    }

    func testCreatedUrlStaysOnlyInTheBoxAndDiesOnClose() async {
        let r = await rig()
        let remote = r.model.remote
        await makeLink(r)
        XCTAssertEqual(remote.created?.url, url)
        XCTAssertEqual(remote.guestLinks.map(\.id), ["g1"])
        XCTAssertNil(r.model.channels.value(guest)?["url"])
        remote.closeCreated()
        XCTAssertNil(remote.created)
        XCTAssertFalse(r.dump().contains("FAKE-CODE"))
    }

    func testCopyUsesTheDoorAndLeavingWipesTheUrl() async {
        let r = await rig()
        var copied: [String] = []
        r.model.remote.copy = { copied.append($0) }
        await makeLink(r)
        r.model.remote.copyCreated()
        XCTAssertEqual(copied, [url])
        r.model.leaveSetup(.connect)
        XCTAssertNil(r.model.remote.created)
        XCTAssertEqual(r.model.remote.shareKeys, [])
    }

    func testLateCreateReplyAfterLeavingIsDropped() async {
        let r = await rig()
        let remote = r.model.remote
        remote.toggleShare("k1")
        remote.askShare()
        r.ch.fake.set(guest, guestReply([link("g1")], created: "g1"))
        r.ch.hold(guest)
        let run = Task { await remote.confirm() }
        await r.until("held") { r.ch.pending(guest) == 1 }
        r.model.leaveSetup(.connect)
        r.ch.release(guest, .success(guestReply([link("g1")], created: "g1")))
        await run.value
        await r.until("list reloaded") { remote.guestLinks.map(\.id) == ["g1"] }
        XCTAssertNil(remote.created)
        XCTAssertNil(r.model.channels.value(guest)?["url"])
    }

    func testUsedLinkDropsTheUrl() async {
        let r = await rig()
        await makeLink(r)
        r.ch.fake.set(guest, guestReply([link("g1", used: true, live: true)]))
        await r.model.remote.reloadGuest()
        XCTAssertNil(r.model.remote.created)
    }

    func testFailedRevokeKeepsTheLinkListed() async {
        let r = await rig()
        let remote = r.model.remote
        await makeLink(r)
        let refused: JSONValue = .object(["ok": .bool(false), "error": .string("off"), "links": .array([])])
        r.ch.hold(guest)
        remote.ask(.revokeLink("g1"))
        let run = Task { await remote.confirm() }
        await r.until("held") { r.ch.pending(guest) == 1 }
        r.ch.fake.set(guest, guestReply([link("g1")]))
        r.ch.release(guest, .success(refused))
        await run.value
        XCTAssertEqual(remote.guestLinks.map(\.id), ["g1"])
        XCTAssertEqual(remote.desk.note?.key, "m4b.share.err.off")
        XCTAssertNotNil(remote.created)
    }

    func testRevokeAsksOnceThenReadsTheList() async {
        let r = await rig()
        let remote = r.model.remote
        await makeLink(r)
        remote.ask(.revokeLink("g1"))
        r.ch.fake.set(guest, guestReply([]))
        await remote.confirm()
        XCTAssertEqual(r.ch.args(guest).filter { $0.first?["op"]?.string == "revoke" }.count, 1)
        XCTAssertEqual(remote.guestLinks, [])
        XCTAssertNil(remote.created)
    }

    func testRelayTokenIsSentOnceAndForgotten() async {
        let r = await rig([relay: relayStatus("none")])
        let remote = r.model.remote
        r.ch.fake.set(token, .object(["ok": .bool(true), "accounts": .array([.object(["id": .string("a1"), "name": .string("Demo")])])]))
        r.ch.fake.set(deploy, okReply)
        remote.relayToken = secret
        remote.askRelayToken()
        XCTAssertEqual(r.ch.args(token), [])
        await remote.confirm()
        XCTAssertEqual(r.ch.args(token), [[.string(secret)]])
        XCTAssertEqual(r.ch.args(deploy), [[.string("a1")]])
        XCTAssertEqual(remote.relayToken, "")
    }

    func testRelayTokenErrorDoesNotEchoTheSecretAndCancelClearsIt() async {
        let r = await rig([relay: relayStatus("none")])
        let remote = r.model.remote
        remote.relayToken = secret
        remote.askRelayToken()
        remote.dropAsk()
        XCTAssertEqual(remote.relayToken, "")
        r.ch.fake.set(token, failReply("token_invalid", "rejected \(secret)"))
        remote.relayToken = secret
        remote.askRelayToken()
        await remote.confirm()
        XCTAssertEqual(remote.desk.note?.key, "m4b.err.token_invalid")
        XCTAssertEqual(remote.relayToken, "")
        XCTAssertFalse(remote.desk.note?.detail?.contains(secret) ?? false)
    }

    func testRelayQuickWithSeveralAccountsAsksWhichOne() async {
        let r = await rig([relay: relayStatus("none")])
        let remote = r.model.remote
        let quick = "ccm:remote-relay-quick"
        let accounts: JSONValue = .array([.object(["id": .string("a1")]), .object(["id": .string("a2")])])
        r.ch.fake.set(quick, .object(["ok": .bool(false), "error": .string("pick_account"), "accounts": accounts]))
        remote.ask(.relayQuick)
        await remote.confirm()
        XCTAssertEqual(remote.relayAccounts.map(\.id), ["a1", "a2"])
        XCTAssertNil(remote.desk.note)
        r.ch.fake.set(quick, okReply)
        await remote.deployRelay("a2")
        XCTAssertEqual(r.ch.args(quick), [[.null], [.string("a2")]])
        XCTAssertEqual(r.ch.args(deploy), [])
    }

    func testRelayOffAsksAndWorkerDeleteLeavesAskingToCore() async {
        let r = await rig()
        let remote = r.model.remote
        remote.ask(.relayOff)
        remote.dropAsk()
        await remote.confirm()
        XCTAssertEqual(r.ch.args(remove), [])
        remote.ask(.relayOff)
        await remote.confirm()
        r.ch.fake.set(remove, failReply("cancelled"))
        await remote.deleteWorker()
        XCTAssertNil(remote.asking)
        XCTAssertNil(remote.desk.note)
        XCTAssertEqual(r.ch.args(remove), [[.object(["deleteWorker": .bool(false)])], [.object(["deleteWorker": .bool(true)])]])
        XCTAssertTrue(remote.relayState.ready)
    }

    func testRelayEventRefetchesStatus() async {
        let r = await rig()
        r.ch.fake.set(relay, relayStatus("none"))
        r.emit("ccm:remote-changed", .object(["devices": .array([]), "relay": .string("off")]))
        await r.until("relay off") { r.model.remote.relayState.state == "none" }
    }
}
