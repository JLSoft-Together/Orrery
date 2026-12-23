import XCTest
import OrreryBridge
@testable import FeatureSettings

@MainActor
final class SetupTelegramTests: XCTestCase {
    private let t0 = 1_765_800_000.0

    private func state(owner: Bool = false, code: String? = nil, until: Double = 0, configured: Bool = true) -> JSONValue {
        .object([
            "configured": .bool(configured), "bot": .string("DemoBot"), "enabled": .bool(true), "receiving": .bool(false),
            "owner": owner ? .object(["id": .number(1), "name": .string("Demo")]) : .null,
            "pairCode": code.map { .string($0) } ?? .null, "pairUntil": code == nil ? .null : .number(until),
            "routes": .array([.object(["project": .string("/w/app"), "chatId": .string("-1"), "threadId": .number(7), "broken": .bool(true), "lastError": .string("gone")])]),
        ])
    }

    private func wrap(_ s: JSONValue) -> JSONValue { .object(["ok": .bool(true), "state": s]) }

    private func rig(_ extra: [String: JSONValue] = [:]) async -> SetupRig {
        let r = await SetupRig(["ccm:telegram-state": state()].merging(extra) { _, b in b }, page: .telegram)
        r.model.telegram.now = { [t0] in Date(timeIntervalSince1970: t0) }
        return r
    }

    func testPairingShowsTheCodeOnlyWhileItIsLive() async {
        let r = await rig(["ccm:telegram-pair": wrap(state(code: "123456", until: (t0 + 65) * 1000))])
        let tele = r.model.telegram
        await tele.startPairing()
        XCTAssertEqual(tele.pairing?.code, "123456")
        XCTAssertEqual(tele.left, 65)
        XCTAssertEqual(tele.pairing?.link, "https://t.me/DemoBot?start=123456")
        XCTAssertFalse(r.model.channels.value("ccm:telegram-state")!.jsonText.contains("123456"))
        tele.now = { [t0] in Date(timeIntervalSince1970: t0 + 66) }
        XCTAssertFalse(tele.tick())
        XCTAssertNil(tele.pairing)
        XCTAssertEqual(tele.desk.note?.key, "m4.tele.pairExpired")
        XCTAssertFalse(r.dump().contains("123456"))
    }

    func testPairedEventEndsThePairing() async {
        let r = await rig(["ccm:telegram-pair": wrap(state(code: "123456", until: (t0 + 65) * 1000))])
        await r.model.telegram.startPairing()
        r.emit("ccm:telegram-event", .object(["state": state(owner: true)]))
        XCTAssertNil(r.model.telegram.pairing)
        XCTAssertEqual(r.model.telegram.current.step, .ready)
        r.emit("ccm:telegram-event", .object(["other": .bool(true)]))
        XCTAssertEqual(r.model.telegram.current.owner, "Demo")
    }

    func testStopAndLeaveCloseTheCode() async {
        let r = await rig(["ccm:telegram-pair": wrap(state(code: "123456", until: (t0 + 65) * 1000))])
        let tele = r.model.telegram
        await tele.startPairing()
        r.ch.fake.set("ccm:telegram-pair", wrap(state()))
        await tele.stopPairing()
        XCTAssertNil(tele.pairing)
        r.ch.fake.set("ccm:telegram-pair", wrap(state(code: "654321", until: (t0 + 65) * 1000)))
        await tele.startPairing()
        XCTAssertNotNil(tele.pairing)
        r.model.page = .about
        XCTAssertNil(tele.pairing)
        await r.until { r.ch.args("ccm:telegram-pair").count == 4 }
        XCTAssertEqual(r.ch.args("ccm:telegram-pair"), [[.bool(true)], [.bool(false)], [.bool(true)], [.bool(false)]])
        r.emit("ccm:telegram-event", .object(["state": state(code: "777777", until: (t0 + 65) * 1000)]))
        XCTAssertNil(tele.pairing)
        XCTAssertFalse(r.dump().contains("777777"))
    }

    func testPairReplyAfterLeavingIsDroppedAndClosed() async {
        let r = await rig()
        let tele = r.model.telegram
        r.ch.hold("ccm:telegram-pair")
        let t = Task { await tele.startPairing() }
        await r.until { r.ch.pending("ccm:telegram-pair") == 1 }
        r.model.page = .about
        r.ch.release("ccm:telegram-pair", .success(wrap(state(code: "123456", until: (t0 + 65) * 1000))))
        await t.value
        XCTAssertNil(tele.pairing)
        await r.until { r.ch.args("ccm:telegram-pair").last == [.bool(false)] }
        XCTAssertFalse(r.dump().contains("123456"))
    }

    func testTokenIsTakenOnSubmitAndOnClose() async {
        let secret = "1234567:fake-bot-token"
        let r = await rig(["ccm:telegram-set": failReply("invalid-token", "token \(secret)")])
        let tele = r.model.telegram
        tele.edit(true)
        tele.token = secret
        await tele.saveToken()
        XCTAssertEqual(r.ch.args("ccm:telegram-set"), [[.object(["token": .string(secret)])]])
        XCTAssertEqual(tele.desk.note?.key, "m4.tele.err.token")
        XCTAssertTrue(tele.editing)
        XCTAssertFalse(r.dump().contains(secret))
        tele.token = secret
        tele.edit(false)
        XCTAssertEqual(tele.token, "")
        tele.edit(true)
        tele.token = secret
        r.model.page = .general
        XCTAssertFalse(r.dump().contains(secret))
        await tele.saveToken()
        XCTAssertEqual(tele.desk.note?.key, "m4.err.empty")
    }

    func testClearAndUnpairAskFirst() async {
        let r = await rig(["ccm:telegram-set": wrap(state(configured: false)), "ccm:telegram-unpair": wrap(state())])
        let tele = r.model.telegram
        tele.ask(.unpair)
        XCTAssertEqual(r.ch.fake.called("ccm:telegram-unpair"), 0)
        tele.dropAsk()
        await tele.confirm()
        XCTAssertEqual(r.ch.fake.called("ccm:telegram-unpair"), 0)
        tele.ask(.unpair)
        await tele.confirm()
        XCTAssertEqual(tele.desk.note, SetupNote("m4.tele.unpaired", ok: true))
        tele.ask(.clearToken)
        await tele.confirm()
        XCTAssertEqual(r.ch.args("ccm:telegram-set"), [[.object(["token": .string("")])]])
        XCTAssertEqual(tele.current.step, .token)
    }

    func testRoutesChatsAndTopics() async {
        let chats: JSONValue = .object(["ok": .bool(true), "chats": .array([
            .object(["chatId": .string("-1"), "title": .string("Team"), "isForum": .bool(true), "botAdmin": .bool(true), "canManageTopics": .bool(true)]),
            .object(["chatId": .string("-2"), "title": .string("Plain"), "isForum": .bool(false)]),
            .object(["chatId": .string("-3"), "isForum": .bool(true), "botAdmin": .bool(true)]),
        ])])
        let r = await rig([
            "ccm:telegram-discover": chats, "ccm:telegram-route-set": failReply("invalid-link"),
            "ccm:telegram-create-topic": wrap(state(owner: true)), "ccm:telegram-route-remove": wrap(state()),
        ])
        let tele = r.model.telegram
        XCTAssertEqual(tele.current.routes.first?.label, "app")
        XCTAssertEqual(tele.current.routes.first?.broken, true)
        await tele.linkTopic("-1", thread: 7)
        XCTAssertEqual(tele.desk.note?.key, "m4.tele.err.project")
        XCTAssertEqual(r.ch.fake.called("ccm:telegram-route-set"), 0)
        tele.choose(project: "/w/app")
        await tele.linkTopic("-1", thread: 7)
        XCTAssertEqual(r.ch.args("ccm:telegram-route-set"), [[.object(["project": .string("/w/app"), "chatId": .string("-1"), "threadId": .number(7)])]])
        XCTAssertEqual(tele.project, "/w/app")
        r.ch.fake.set("ccm:telegram-route-set", wrap(state()))
        await tele.linkTopic("-1", thread: 7)
        XCTAssertNil(tele.project)
        await tele.findGroups()
        XCTAssertEqual(tele.chats, [TeleChat(id: "-1", title: "Team", ready: true), TeleChat(id: "-3", title: "-3", ready: false)])
        XCTAssertEqual(TeleChat.forums(.object(["chats": .array([.object(["chatId": .string("-1"), "isForum": .bool(true), "topics": .array([.object(["threadId": .number(5), "name": .string("Build")])])])])])).first?.topics, [TeleTopic(id: 5, name: "Build")])
        tele.choose(project: "/w/app")
        await tele.createTopic("-1")
        XCTAssertEqual(r.ch.args("ccm:telegram-create-topic"), [[.object(["chatId": .string("-1"), "project": .string("/w/app"), "name": .string("app")])]])
        await tele.removeRoute("/w/app")
        XCTAssertEqual(r.ch.args("ccm:telegram-route-remove"), [[.string("/w/app")]])
    }

    func testDiscoverReplyAfterLeavingIsDropped() async {
        let r = await rig()
        let tele = r.model.telegram
        r.ch.hold("ccm:telegram-discover")
        let t = Task { await tele.findGroups() }
        await r.until { r.ch.pending("ccm:telegram-discover") == 1 }
        r.model.page = .general
        r.ch.release("ccm:telegram-discover", .success(.object(["ok": .bool(true), "chats": .array([])])))
        await t.value
        XCTAssertNil(tele.chats)
    }

    func testBadBotNameGivesNoLink() {
        let now = t0 * 1000
        let bad: JSONValue = .object(["bot": .string("a/b"), "pairCode": .string("123456"), "pairUntil": .number(now + 1000)])
        XCTAssertNil(TelePairing(bad, now: now)?.link)
        XCTAssertNil(TelePairing(bad, now: now + 1000))
    }
}
