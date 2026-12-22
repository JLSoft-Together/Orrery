import XCTest
import OrreryBridge
@testable import FeatureSettings

@MainActor
final class SetupRemoteTests: XCTestCase {
    private let t0 = 1_765_800_000.0
    private let start = "ccm:remote-pair-start"
    private let cancel = "ccm:remote-pair-cancel"

    private func phone(_ id: String, _ role: String, pairedAt: Double = 1) -> JSONValue {
        .object(["deviceId": .string(id), "name": .string("Phone \(id)"), "alias": .string(""), "role": .string(role), "state": .string("idle"), "pairedAt": .number(pairedAt)])
    }

    private func status(_ phones: [JSONValue], pairing: Bool = false, rev: Double = 1, ended: String? = nil, enabled: Bool = true) -> JSONValue {
        .object([
            "enabled": .bool(enabled), "running": .bool(enabled), "relay": .string("off"), "keepAwake": .bool(true), "guardRev": .number(rev),
            "devices": .array(phones), "pairing": pairing ? .object(["exp": .number(t0 + 600), "relay": .bool(false)]) : .null,
            "pairEnded": ended.map { .string($0) } ?? .null,
        ])
    }

    private func rig(_ extra: [String: JSONValue] = [:]) async -> SetupRig {
        let base: [String: JSONValue] = [
            "ccm:remote-status": status([phone("a", "view"), phone("b", "full")]),
            start: .object(["qr": .string("FAKE-QR-PAYLOAD"), "exp": .number(t0 + 600), "relay": .bool(false)]),
            cancel: .bool(true),
        ]
        let r = await SetupRig(base.merging(extra) { _, b in b }, page: .connect)
        r.model.remote.now = { [t0] in Date(timeIntervalSince1970: t0) }
        return r
    }

    private func showing(_ r: SetupRig) async {
        r.model.remote.startPairing()
        await r.model.remote.pairing.settle()
        XCTAssertEqual(r.model.remote.pairing.phase, .showing(qr: "FAKE-QR-PAYLOAD"))
    }

    func testQrExpiresAndIsWiped() async {
        let r = await rig()
        await showing(r)
        let pair = r.model.remote.pairing
        XCTAssertEqual(pair.left, 600)
        r.model.remote.now = { [t0] in Date(timeIntervalSince1970: t0 + 599.5) }
        XCTAssertTrue(pair.tick())
        XCTAssertEqual(pair.left, 1)
        r.model.remote.now = { [t0] in Date(timeIntervalSince1970: t0 + 600) }
        XCTAssertFalse(pair.tick())
        XCTAssertEqual(pair.phase, .ended(.expired))
        await pair.settle()
        XCTAssertEqual(r.ch.fake.called(cancel), 1)
        XCTAssertFalse(r.dump().contains("FAKE-QR-PAYLOAD"))
    }

    func testStopAndLeaveWipeTheQr() async {
        let r = await rig()
        let pair = r.model.remote.pairing
        await showing(r)
        pair.stop()
        XCTAssertEqual(pair.phase, .idle)
        await pair.settle()
        await showing(r)
        r.model.page = .general
        XCTAssertEqual(pair.phase, .idle)
        await pair.settle()
        XCTAssertEqual(r.ch.fake.called(cancel), 2)
        XCTAssertFalse(r.dump().contains("FAKE-QR-PAYLOAD"))
    }

    func testLateStartReplyIsDroppedAndClosedBeforeTheNextStart() async {
        let r = await rig()
        let pair = r.model.remote.pairing
        r.ch.hold(start)
        r.model.remote.startPairing()
        await r.until { r.ch.pending(self.start) == 1 }
        pair.stop()
        r.model.remote.startPairing()
        XCTAssertEqual(pair.phase, .starting)
        r.ch.release(start, .success(.object(["qr": .string("OLD-QR"), "exp": .number(t0 + 600)])))
        await pair.settle()
        XCTAssertEqual(pair.phase, .showing(qr: "FAKE-QR-PAYLOAD"))
        XCTAssertEqual(r.ch.fake.calls.map(\.0).filter { $0 == start || $0 == cancel }, [start, cancel, start])
    }

    func testStartFailures() async {
        let r = await rig([start: .null])
        r.model.remote.startPairing()
        await r.model.remote.pairing.settle()
        XCTAssertEqual(r.model.remote.pairing.phase, .ended(.failed))
        XCTAssertEqual(r.ch.fake.called(cancel), 0)
        let off = await rig(["ccm:remote-status": status([], enabled: false)])
        off.model.remote.startPairing()
        XCTAssertEqual(off.model.remote.pairing.phase, .idle)
        XCTAssertEqual(off.ch.fake.called(start), 0)
    }

    func testPhoneJoinsAndStaleEventsDoNotEndThePairing() async {
        let r = await rig()
        let pair = r.model.remote.pairing
        await showing(r)
        let old = [phone("a", "view"), phone("b", "full")]
        r.ch.fake.set("ccm:remote-status", status(old, pairing: true))
        let n = r.ch.fake.called("ccm:remote-status")
        r.emit("ccm:remote-changed", status(old))
        await r.until { r.ch.fake.called("ccm:remote-status") == n + 1 }
        XCTAssertEqual(pair.phase, .showing(qr: "FAKE-QR-PAYLOAD"))
        r.ch.fake.set("ccm:remote-status", status(old))
        r.emit("ccm:remote-changed", status(old))
        await r.until { pair.phase == .linking }
        r.emit("ccm:remote-changed", status([phone("a", "view", pairedAt: 9), phone("b", "full")]))
        XCTAssertEqual(pair.phase, .paired("Phone a"))
    }

    func testTooManyTries() async {
        let r = await rig()
        await showing(r)
        let s = status([phone("a", "view"), phone("b", "full")], ended: "tries")
        r.ch.fake.set("ccm:remote-status", s)
        r.emit("ccm:remote-changed", s)
        await r.until { r.model.remote.pairing.phase == .ended(.tries) }
    }

    func testRaisingARoleAsksAndLoweringDoesNot() async {
        let ch = "ccm:remote-device-role"
        let r = await rig([ch: .bool(true)])
        let remote = r.model.remote
        await remote.setRole(remote.phones[1], .chat)
        XCTAssertEqual(r.ch.args(ch), [[.object(["deviceId": .string("b"), "role": .string("chat")])]])
        for role in [PhoneRole.chat, .full] {
            await remote.setRole(remote.phones[0], role)
            XCTAssertEqual(r.ch.fake.called(ch), 1)
            XCTAssertEqual(remote.asking, .raise(id: "a", name: "Phone a", role: role))
            remote.dropAsk()
            await remote.confirm()
            XCTAssertEqual(r.ch.fake.called(ch), 1)
        }
        await remote.setRole(remote.phones[0], .full)
        await remote.confirm()
        XCTAssertEqual(r.ch.args(ch).last, [.object(["deviceId": .string("a"), "role": .string("full")])])
        r.ch.fake.set(ch, .bool(false))
        await remote.setRole(remote.phones[1], .view)
        XCTAssertEqual(remote.desk.note, SetupNote("m4.remote.failed", arg: "failed"))
    }

    func testRaiseIsSkippedWhenThePhoneIsGone() async {
        let r = await rig(["ccm:remote-device-role": .bool(true)])
        let remote = r.model.remote
        await remote.setRole(remote.phones[0], .full)
        r.emit("ccm:remote-changed", status([phone("b", "full")]))
        await remote.confirm()
        XCTAssertEqual(r.ch.fake.called("ccm:remote-device-role"), 0)
        XCTAssertEqual(remote.desk.note?.key, "m4.remote.gone")
    }

    func testUnknownRoleIsTheLowest() {
        let list = PairedDevice.list(status([phone("a", "root")]))
        XCTAssertEqual(list.first?.phoneRole, .view)
        XCTAssertEqual(list.first?.name, "Phone a")
    }

    func testRevokeOneAndAllAskOnce() async {
        let r = await rig(["ccm:remote-revoke": .bool(true), "ccm:remote-revoke-all": .bool(true)])
        let remote = r.model.remote
        remote.ask(.revokeAll)
        XCTAssertEqual(r.ch.fake.called("ccm:remote-revoke-all"), 0)
        remote.dropAsk()
        await remote.confirm()
        XCTAssertEqual(r.ch.fake.called("ccm:remote-revoke-all"), 0)
        remote.ask(.revokeAll)
        await remote.confirm()
        await remote.confirm()
        XCTAssertEqual(r.ch.args("ccm:remote-revoke-all"), [[]])
        remote.ask(.revoke(id: "a", name: "Phone a"))
        await remote.confirm()
        XCTAssertEqual(r.ch.args("ccm:remote-revoke"), [[.string("a")]])
    }

    func testRenameKeepsTheTextOnFailure() async {
        let ch = "ccm:remote-device-rename"
        let r = await rig([ch: .bool(false)])
        let remote = r.model.remote
        remote.rename(remote.phones[0])
        XCTAssertEqual(remote.alias, "Phone a")
        remote.alias = "Desk"
        await remote.saveName()
        XCTAssertEqual(remote.renaming, "a")
        r.ch.fake.set(ch, .bool(true))
        await remote.saveName()
        XCTAssertNil(remote.renaming)
        XCTAssertEqual(r.ch.args(ch).last, [.object(["deviceId": .string("a"), "name": .string("Desk")])])
    }

    func testCheckMapsProbesAndLateReplyIsDropped() async {
        let ch = "ccm:remote-check"
        let r = await rig([ch: .object(["lan": .object(["ok": .bool(true), "ms": .number(12)]), "relay": .object(["state": .string("online")]), "push": .object(["ok": .bool(false), "error": .string("rate")])])])
        let remote = r.model.remote
        await remote.check("a")
        guard case .done(let lan, let relay, let push)? = remote.checks["a"] else { return XCTFail("no result") }
        XCTAssertEqual([lan.key, relay.key, push.key], ["m4.remote.check.ok", "m4.remote.check.noReply", "m4.remote.check.rate"])
        XCTAssertEqual(lan.ms, 12)
        r.ch.fake.set(ch, .null)
        await remote.check("a")
        XCTAssertEqual(remote.checks["a"], .failed)
        r.ch.hold(ch)
        let t = Task { await remote.check("b") }
        await r.until { r.ch.pending(ch) == 1 }
        r.model.page = .general
        r.ch.release(ch, .success(.null))
        await t.value
        XCTAssertTrue(remote.checks.isEmpty)
    }

    func testEnableAsksAndKeepAwakeStoresTheStatus() async {
        let r = await rig(["ccm:remote-enable": status([]), "ccm:remote-keep-awake": .object(["keepAwake": .bool(false), "devices": .array([])])])
        let remote = r.model.remote
        await remote.setEnabled(true)
        XCTAssertEqual(remote.asking, .enable)
        XCTAssertEqual(r.ch.fake.called("ccm:remote-enable"), 0)
        await remote.confirm()
        XCTAssertEqual(r.ch.args("ccm:remote-enable"), [[.bool(true)]])
        await remote.setKeepAwake(false)
        XCTAssertFalse(remote.keepAwake)
    }

    func testGuardOpsAskAndReportCoreErrors() async {
        let ch = "ccm:remote-guard"
        let r = await rig()
        let remote = r.model.remote
        let sent = { r.ch.args(ch).compactMap(\.first).filter { $0["op"]?.string != "get" } }
        remote.askTrust()
        XCTAssertEqual(remote.desk.note?.key, "m4.remote.cidr.empty")
        remote.trustText = " 0.0.0.0/0 "
        remote.askTrust()
        XCTAssertEqual(remote.asking, .trust("0.0.0.0/0"))
        XCTAssertTrue(sent().isEmpty)
        r.ch.fake.set(ch, failReply("invalid"))
        await remote.confirm()
        XCTAssertEqual(remote.desk.note?.key, "m4.remote.cidr.invalid")
        XCTAssertEqual(remote.trustText, " 0.0.0.0/0 ")
        r.ch.fake.set(ch, SettingsFixtures.replies[ch]!)
        remote.blockText = "203.0.113.0/24"
        remote.ttl = .forever
        remote.askBlock()
        await remote.confirm()
        XCTAssertEqual(remote.blockText, "")
        await remote.untrust("192.168.1.0/24")
        remote.ask(.unblock("203.0.113.9"))
        await remote.confirm()
        let row = GuardState(SettingsFixtures.replies[ch]).log[0]
        remote.ask(.notMe(who: row.who, row: row.id, args: row.notMe!))
        await remote.confirm()
        XCTAssertEqual(sent(), [
            .object(["op": .string("trust-add"), "cidr": .string("0.0.0.0/0")]),
            .object(["op": .string("block"), "cidr": .string("203.0.113.0/24"), "ttl": .null]),
            .object(["op": .string("trust-remove"), "cidr": .string("192.168.1.0/24")]),
            .object(["op": .string("unblock"), "key": .string("203.0.113.9")]),
            .object(["op": .string("not-me"), "device": .string("p1"), "ip": .string("192.168.1.31")]),
        ])
    }

    func testEventBeatsALateStatusReplyAndGuardFollowsItsRevision() async {
        let ch = "ccm:remote-status"
        let r = await rig()
        let guards = r.ch.fake.called("ccm:remote-guard")
        r.ch.hold(ch)
        let t = Task { await r.model.channels.fetch(ch) }
        await r.until { r.ch.pending(ch) == 1 }
        r.emit("ccm:remote-changed", status([phone("z", "view")], rev: 2))
        r.ch.release(ch, .success(status([])))
        await t.value
        XCTAssertEqual(r.model.remote.phones.map(\.id), ["z"])
        await r.until { r.ch.fake.called("ccm:remote-guard") == guards + 1 }
        r.emit("ccm:remote-changed", .object(["x": .null]))
        XCTAssertEqual(r.model.remote.phones.map(\.id), ["z"])
    }

    func testLogIsNewestFirstAndCapped() {
        let rows = (0..<60).map { JSONValue.object(["at": .number(Double($0)), "ip": .string("10.0.0.1")]) }
        let g = GuardState(.object(["state": .object(["log": .array(rows)])]))
        XCTAssertEqual(g.log.count, GuardState.logMax)
        XCTAssertEqual(g.log.first?.at, 59)
        XCTAssertEqual(GuardState.whyKey("zzz"), "m4.remote.why.other")
    }
}
