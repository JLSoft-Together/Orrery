import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureSettings

@MainActor
final class ConnectCardTests: XCTestCase {
    private func card(_ c: ConnectCard, _ v: JSONValue?) -> ConnectCardState { ConnectCardState.of(c, v) }

    func testEveryCardHasOneStatusAndOneButton() {
        let none = card(.phone, .object(["devices": .array([])]))
        XCTAssertEqual([none.key, none.action], ["k1.card.phone.none", "k1.card.phone.pair"])
        XCTAssertTrue(none.primary)
        let live = card(.phone, .object(["devices": .array([.object(["deviceId": .string("a"), "state": .string("connected")]), .object(["deviceId": .string("b")])])]))
        XCTAssertEqual(live, ConnectCardState(.phone, .done, "live", arg: "2", action: "k1.card.manage"))
        let on = card(.telegram, .object(["configured": .bool(true), "bot": .string("jin_bot"), "owner": .object(["name": .string("Jin")])]))
        XCTAssertEqual(on, ConnectCardState(.telegram, .done, "on", arg: "@jin_bot", action: "k1.card.manage"))
        let failed = card(.telegram, .object(["configured": .bool(true), "owner": .object(["name": .string("Jin")]), "lastError": .string("x")]))
        XCTAssertEqual(failed.status, .error)
        XCTAssertEqual(card(.telegram, .object(["configured": .bool(true)])).key, "k1.card.telegram.half")
        XCTAssertEqual(card(.telegram, nil).action, "k1.card.telegram.connect")
        XCTAssertEqual(card(.devices, .object(["devices": .array([.object([:])])])).arg, "1")
        XCTAssertEqual(card(.github, .object(["accounts": .array([.object(["id": .string("1"), "login": .string("jin"), "isDefault": .bool(true)])])])).arg, "jin")
        XCTAssertEqual(card(.github, nil).key, "k1.card.github.none")
        for c in ConnectCard.allCases {
            let s = card(c, nil)
            for k in [c.titleKey, c.subKey, s.key, s.action] {
                XCTAssertNotEqual(L.s(k, in: .en), k)
                XCTAssertNotEqual(L.s(k, in: .vi), k)
            }
        }
    }

    func testCardButtonsOpenTheSheetsOrTheFolds() async {
        let r = await SetupRig(["ccm:remote-status": .object(["enabled": .bool(true), "devices": .array([])])], page: .connect)
        r.model.cardAction(.phone)
        XCTAssertEqual(r.model.dialog, .pairPhone)
        r.model.closeDialog()
        r.model.cardAction(.telegram)
        XCTAssertEqual(r.model.dialog, .telegram)
        r.model.closeDialog()
        r.model.cardAction(.github)
        XCTAssertTrue(r.model.isAdvancedOpen(.connect))
        var paired = 0
        r.model.onPairDevice = { paired += 1 }
        r.model.cardAction(.devices)
        XCTAssertEqual(paired, 1)
        r.model.channels.put("ccm:remote-status", .object(["devices": .array([.object(["deviceId": .string("a")])])]))
        r.model.cardAction(.phone)
        XCTAssertNil(r.model.dialog)
        XCTAssertTrue(r.model.manageOpen)
    }

    func testSearchJumpOpensTheFoldThatHoldsTheEntry() async {
        let r = await SetupRig(page: .connect)
        for id in ["phone", "remote", "remoteDevices", "remoteLog", "remoteTrust"] {
            r.model.manageOpen = false
            XCTAssertTrue(r.model.navigate(to: id), id)
            XCTAssertTrue(r.model.manageOpen, id)
        }
        XCTAssertTrue(r.model.navigate(to: "devices"))
        XCTAssertTrue(r.model.isAdvancedOpen(.connect))
    }
}

@MainActor
final class PairSheetTests: XCTestCase {
    private let t0 = 1_765_800_000.0
    private let start = "ccm:remote-pair-start"
    private let cancel = "ccm:remote-pair-cancel"

    private func status(_ enabled: Bool) -> JSONValue {
        .object(["enabled": .bool(enabled), "running": .bool(enabled), "devices": .array([])])
    }

    private func qr(_ text: String = "FAKE-QR", relay: Bool = false) -> JSONValue {
        .object(["qr": .string(text), "exp": .number(t0 + 600), "relay": .bool(relay)])
    }

    private func rig(_ extra: [String: JSONValue] = [:]) async -> SetupRig {
        let base: [String: JSONValue] = [
            "ccm:remote-status": status(true), start: qr(), cancel: .bool(true),
            "ccm:remote-relay-status": .object(["state": .string("none")]),
        ]
        let r = await SetupRig(base.merging(extra) { _, b in b }, page: .general)
        r.model.remote.now = { [t0] in Date(timeIntervalSince1970: t0) }
        return r
    }

    private func opened(_ r: SetupRig) async -> PairSheetModel {
        let sheet = r.model.pairSheet
        await sheet.open()
        await sheet.pairing.settle()
        return sheet
    }

    func testOpensWithFullAccessCodeAndRoleChangeAsksForANewOne() async {
        let r = await rig()
        let sheet = await opened(r)
        XCTAssertEqual(sheet.body, .code)
        XCTAssertEqual(sheet.pairing.phase, .showing(qr: "FAKE-QR"))
        XCTAssertEqual(r.ch.args(start), [[.object(["role": .string("full")])]])
        sheet.pick(.chat)
        await sheet.pairing.settle()
        XCTAssertEqual(r.ch.args(start).last, [.object(["role": .string("chat")])])
        XCTAssertEqual(r.ch.fake.called(cancel), 1)
        var copied = ""
        r.model.remote.copy = { copied = $0 }
        sheet.copyLink()
        XCTAssertEqual(copied, "FAKE-QR")
        XCTAssertTrue(sheet.copied)
        sheet.close()
        await sheet.pairing.settle()
        XCTAssertEqual(sheet.pairing.phase, .idle)
        XCTAssertEqual(r.ch.fake.called(cancel), 2)
    }

    func testAccessOffWaitsForOneClickAndAsksNoSecondQuestion() async {
        let r = await rig(["ccm:remote-status": status(false), "ccm:remote-enable": status(true)])
        let sheet = await opened(r)
        XCTAssertEqual(sheet.body, .enable)
        XCTAssertEqual(r.ch.fake.called(start), 0)
        await sheet.enable()
        await sheet.pairing.settle()
        XCTAssertNil(r.model.remote.asking)
        XCTAssertEqual(r.ch.args("ccm:remote-enable"), [[.bool(true)]])
        XCTAssertEqual(sheet.body, .code)
        XCTAssertEqual(sheet.pairing.phase, .showing(qr: "FAKE-QR"))
    }

    func testStatusReplyAfterCloseStartsNothing() async {
        let r = await rig()
        r.ch.hold("ccm:remote-status")
        let sheet = r.model.pairSheet
        let t = Task { await sheet.open() }
        await r.until { r.ch.pending("ccm:remote-status") == 1 }
        sheet.close()
        r.ch.release("ccm:remote-status", .success(status(true)))
        await t.value
        await sheet.pairing.settle()
        XCTAssertEqual(r.ch.fake.called(start), 0)
    }

    func testCloseWhileStartingDropsTheCodeAndClosesTheSlot() async {
        let r = await rig()
        r.ch.hold(start)
        let sheet = r.model.pairSheet
        await sheet.open()
        await r.until { r.ch.pending(self.start) == 1 }
        sheet.close()
        r.ch.release(start, .success(qr("OLD")))
        await sheet.pairing.settle()
        XCTAssertEqual(sheet.pairing.phase, .idle)
        XCTAssertEqual(r.ch.fake.called(cancel), 1)
    }

    func testNoAppTabShowsTheDownloadLinkAndStopsItOnClose() async {
        let r = await rig(["ccm:remote-install": .object(["ok": .bool(true), "page": .string("/apk"), "port": .number(4321), "addresses": .array([.string("192.168.1.5")]), "exp": .number(t0 + 600)])])
        let sheet = await opened(r)
        await sheet.select(.noApp)
        XCTAssertEqual(sheet.apkLink, "http://192.168.1.5:4321/apk")
        XCTAssertFalse(sheet.apkFailed)
        sheet.close()
        await r.until { r.ch.args("ccm:remote-install").last == [.object(["op": .string("stop")])] }
    }

    func testNoApkFileShowsTheFallback() async {
        let r = await rig(["ccm:remote-install": failReply("apk")])
        let sheet = await opened(r)
        await sheet.select(.noApp)
        XCTAssertNil(sheet.apkLink)
        XCTAssertTrue(sheet.apkFailed)
    }

    func testAwayAsksOnceThenDeploysTheOnlyAccountAndMakesANewCode() async {
        let pick: JSONValue = .object(["ok": .bool(false), "code": .string("pick_account"), "accounts": .array([.object(["id": .string("a1"), "name": .string("Demo")])])])
        let r = await rig(["ccm:remote-relay-quick": pick])
        let sheet = await opened(r)
        XCTAssertEqual(sheet.away, .off)
        sheet.askAway()
        XCTAssertTrue(sheet.askingAway)
        XCTAssertEqual(r.ch.fake.called("ccm:remote-relay-quick"), 0)
        r.ch.hold("ccm:remote-relay-quick")
        let t = Task { await sheet.confirmAway() }
        await r.until { r.ch.pending("ccm:remote-relay-quick") == 1 }
        r.ch.fake.set("ccm:remote-relay-quick", .object(["ok": .bool(true)]))
        r.ch.fake.set("ccm:remote-relay-status", .object(["state": .string("ready")]))
        r.ch.release("ccm:remote-relay-quick", .success(pick))
        await t.value
        await sheet.pairing.settle()
        XCTAssertEqual(r.ch.args("ccm:remote-relay-quick"), [[.null], [.string("a1")]])
        XCTAssertEqual(sheet.away, .on)
        XCTAssertEqual(r.ch.fake.called(start), 2)
        XCTAssertEqual(r.model.remote.desk.note?.key, "k1.pair.awayDone")
    }


    func testBusyDeskKeepsTheShimmerAndLoadsTheApkWhenFree() async {
        let r = await rig(["ccm:remote-install": .object(["ok": .bool(true), "page": .string("/apk"), "port": .number(4321), "addresses": .array([.string("192.168.1.5")]), "exp": .number(t0 + 600)])])
        let sheet = await opened(r)
        r.ch.hold("ccm:remote-keep-awake")
        let busy = Task { await r.model.remote.setKeepAwake(true) }
        await r.until { r.ch.pending("ccm:remote-keep-awake") == 1 }
        let load = Task { await sheet.select(.noApp) }
        for _ in 0..<20 { await Task.yield() }
        XCTAssertFalse(sheet.apkFailed)
        XCTAssertNil(sheet.apkLink)
        r.ch.release("ccm:remote-keep-awake", .success(.bool(true)))
        await busy.value
        await load.value
        XCTAssertFalse(sheet.apkFailed)
        XCTAssertEqual(sheet.apkLink, "http://192.168.1.5:4321/apk")
    }

    func testGoingBackFromNoAppAfterPairingOpensNoNewCode() async {
        let r = await rig(["ccm:remote-install": failReply("apk")])
        let sheet = await opened(r)
        sheet.pairing.seen(.object(["devices": .array([.object(["deviceId": .string("n"), "name": .string("Pixel"), "pairedAt": .number((t0 + 5) * 1000)])])]))
        let done = sheet.pairing.phase
        XCTAssertEqual(done, .paired("Pixel"))
        await sheet.select(.noApp)
        await sheet.select(.have)
        await sheet.pairing.settle()
        XCTAssertEqual(sheet.pairing.phase, done)
        XCTAssertEqual(r.ch.fake.called(start), 1)
    }

    func testClosingTheSheetAfterThePageLeftUnderItStillStopsTheCode() async {
        let r = await rig()
        r.model.open(.pairPhone)
        let sheet = r.model.pairSheet
        await r.until { sheet.pairing.phase == .showing(qr: "FAKE-QR") }
        r.model.leaveSetup(.connect)
        await sheet.pairing.settle()
        XCTAssertEqual(sheet.pairing.phase, .showing(qr: "FAKE-QR"))
        r.model.closeDialog()
        await sheet.pairing.settle()
        XCTAssertEqual(sheet.pairing.phase, .idle)
    }

    func testSheetAndPaletteKeysExist() {
        let keys = PairTab.allCases.map(\.key) + PhoneRole.allCases.flatMap { [$0.key, "set.remote.role.\($0.rawValue).hint"] } + TeleSheetStep.allCases.map(\.key)
        for k in keys {
            XCTAssertNotEqual(L.s(k, in: .en), k)
            XCTAssertNotEqual(L.s(k, in: .vi), k)
        }
    }
}

@MainActor
final class TeleSheetTests: XCTestCase {
    private let t0 = 1_765_800_000.0
    private let token = "1234567890:AAEhBP0av28kz0f8TJZr3W7qK2abcdEFGHij"
    private let check = "ccm:telegram-check-token"

    private func state(configured: Bool, owner: Bool = false, code: Bool = false, receiving: Bool = false, routes: Bool = true) -> JSONValue {
        .object([
            "configured": .bool(configured), "bot": .string("DemoBot"), "enabled": .bool(false), "receiving": .bool(receiving),
            "owner": owner ? .object(["name": .string("Demo")]) : .null,
            "pairCode": code ? .string("123456") : .null, "pairUntil": code ? .number((t0 + 600) * 1000) : .null,
            "routes": .array(routes ? [.object(["project": .string("/w/app"), "chatId": .string("-1")])] : []),
        ])
    }

    private func wrap(_ s: JSONValue) -> JSONValue { .object(["ok": .bool(true), "state": s]) }

    private func rig(_ extra: [String: JSONValue] = [:]) async -> (SetupRig, Clip) {
        let base: [String: JSONValue] = [
            "ccm:telegram-state": state(configured: false), check: .object(["ok": .bool(true), "bot": .string("demo_bot")]),
            "ccm:telegram-set": wrap(state(configured: true)), "ccm:telegram-pair": wrap(state(configured: true, code: true)),
            "ccm:telegram-test": .object(["ok": .bool(true)]),
        ]
        let r = await SetupRig(base.merging(extra) { _, b in b }, page: .general)
        r.model.telegram.now = { [t0] in Date(timeIntervalSince1970: t0) }
        let clip = Clip()
        clip.text = token
        r.model.doors.readClipboard = {
            clip.reads += 1
            return clip.text
        }
        return (r, clip)
    }

    final class Clip {
        var text: String?
        var reads = 0
    }

    func testClipboardIsReadOnlyOnFocusWhileAskingForAToken() async {
        let (r, clip) = await rig()
        let sheet = r.model.teleSheet
        await sheet.windowFocused()
        await sheet.open()
        XCTAssertEqual(clip.reads, 0)
        await sheet.windowFocused()
        XCTAssertEqual(clip.reads, 1)
        XCTAssertEqual(sheet.found?.bot, "@demo_bot")
        await sheet.windowFocused()
        XCTAssertEqual(r.ch.fake.called(check), 1)
        r.model.channels.put("ccm:telegram-state", state(configured: true))
        await sheet.windowFocused()
        XCTAssertEqual(clip.reads, 2)
        sheet.close()
        await sheet.windowFocused()
        XCTAssertEqual(clip.reads, 2)
    }

    func testOnlyABotTokenShapeIsTakenAndItIsNeverShownWhole() async {
        XCTAssertEqual(BotToken.shaped("  \(token)\n"), token)
        for bad in ["hello", "12:abc", "abcdefgh:AAEhBP0av28kz0f8TJZr3W7qK2abcdEFGHij", "1234567890:short", "1234567890:AAEhBP0av28kz0f8TJZr3W7qK2abcd EFGHij"] {
            XCTAssertNil(BotToken.shaped(bad), bad)
        }
        let (r, clip) = await rig()
        clip.text = "just a note"
        let sheet = r.model.teleSheet
        await sheet.open()
        await sheet.windowFocused()
        XCTAssertNil(sheet.found)
        clip.text = token
        await sheet.windowFocused()
        var out = ""
        dump(sheet.found, to: &out)
        out += "\(String(describing: sheet.found)) \(sheet.found?.masked ?? "")"
        XCTAssertFalse(out.contains("AAEh"))
        XCTAssertFalse(out.contains("567890"))
        XCTAssertTrue(BotToken.masked(token).hasPrefix("1234"))
    }

    func testRefusedTokenIsMarkedAndCannotBeUsed() async {
        let (r, _) = await rig([check: .object(["ok": .bool(false), "error": .string("token")])])
        let sheet = r.model.teleSheet
        await sheet.open()
        await sheet.windowFocused()
        XCTAssertEqual(sheet.found?.bad, true)
        await sheet.useFound()
        XCTAssertEqual(r.ch.fake.called("ccm:telegram-set"), 0)
    }

    func testLateCheckReplyIsDroppedAfterReopen() async {
        let (r, _) = await rig()
        let sheet = r.model.teleSheet
        await sheet.open()
        r.ch.hold(check)
        let t = Task { await sheet.windowFocused() }
        await r.until { r.ch.pending(self.check) == 1 }
        sheet.close()
        await sheet.open()
        r.ch.release(check, .success(.object(["ok": .bool(true), "bot": .string("old_bot")])))
        await t.value
        XCTAssertNil(sheet.found)
    }

    func testGoodTokenPairsByItselfThenTurnsReceivingOnAndSendsATest() async {
        let (r, _) = await rig()
        let sheet = r.model.teleSheet
        await sheet.open()
        await sheet.windowFocused()
        await sheet.useFound()
        XCTAssertEqual(r.ch.args("ccm:telegram-pair"), [[.bool(true)]])
        XCTAssertEqual(sheet.step, .start)
        XCTAssertNil(sheet.found)
        r.ch.fake.set("ccm:telegram-set", wrap(state(configured: true, owner: true, receiving: true)))
        r.emit("ccm:telegram-event", .object(["state": state(configured: true, owner: true)]))
        await r.until { sheet.testSent }
        XCTAssertEqual(r.ch.args("ccm:telegram-set").last, [.object(["enabled": .bool(true), "receiving": .bool(true)])])
        XCTAssertEqual(r.ch.fake.called("ccm:telegram-test"), 1)
        XCTAssertEqual(sheet.step, .done)
        XCTAssertFalse(r.dump().contains("AAEh"))
    }


    func testWithNoReportGroupNothingIsSentAndItIsNotClaimed() async {
        let (r, _) = await rig()
        let sheet = r.model.teleSheet
        await sheet.open()
        await sheet.windowFocused()
        await sheet.useFound()
        r.ch.fake.set("ccm:telegram-set", wrap(state(configured: true, owner: true, receiving: true, routes: false)))
        r.emit("ccm:telegram-event", .object(["state": state(configured: true, owner: true, routes: false)]))
        await r.until { r.ch.args("ccm:telegram-set").last == [.object(["enabled": .bool(true), "receiving": .bool(true)])] && r.model.telegram.desk.idle }
        for _ in 0..<20 { await Task.yield() }
        XCTAssertFalse(sheet.testSent)
        XCTAssertEqual(r.ch.fake.called("ccm:telegram-test"), 0)
        await r.model.telegram.sendTest()
        XCTAssertEqual(r.model.telegram.desk.note?.key, "m4.tele.noRoute")
        XCTAssertNotEqual(r.model.telegram.desk.note?.ok, true)
    }

    func testNetworkFailureIsNotABadTokenAndIsCheckedAgain() async {
        let (r, _) = await rig([check: .object(["ok": .bool(false), "error": .string("network")])])
        let sheet = r.model.teleSheet
        await sheet.open()
        await sheet.windowFocused()
        XCTAssertEqual(sheet.found?.bad, false)
        r.ch.fake.set(check, .object(["ok": .bool(true), "bot": .string("demo_bot")]))
        await sheet.windowFocused()
        XCTAssertEqual(r.ch.fake.called(check), 2)
        XCTAssertEqual(sheet.found?.bot, "@demo_bot")
    }

    func testClosingTheSheetAfterThePageLeftUnderItStillStopsThePair() async {
        let (r, _) = await rig()
        r.model.open(.telegram)
        let sheet = r.model.teleSheet
        await r.until { sheet.isOpen }
        await sheet.windowFocused()
        await sheet.useFound()
        r.model.leaveSetup(.connect)
        XCTAssertNotNil(r.model.telegram.pairing)
        r.model.closeDialog()
        XCTAssertNil(r.model.telegram.pairing)
        await r.until { r.ch.args("ccm:telegram-pair").last == [.bool(false)] }
    }

    func testClosingStopsTheWaitingPair() async {
        let (r, _) = await rig()
        let sheet = r.model.teleSheet
        await sheet.open()
        await sheet.windowFocused()
        await sheet.useFound()
        XCTAssertNotNil(r.model.telegram.pairing)
        sheet.close()
        XCTAssertNil(r.model.telegram.pairing)
        await r.until { r.ch.args("ccm:telegram-pair").last == [.bool(false)] }
        r.emit("ccm:telegram-event", .object(["state": state(configured: true, owner: true)]))
        XCTAssertEqual(r.ch.fake.called("ccm:telegram-test"), 0)
    }
}
