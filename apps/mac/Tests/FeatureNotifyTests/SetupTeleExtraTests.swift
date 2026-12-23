import XCTest
import OrreryBridge
@testable import FeatureSettings

@MainActor
final class SetupTeleExtraTests: XCTestCase {
    private let set = "ccm:telegram-set"

    private func state(_ templates: [JSONValue]) -> JSONValue {
        .object([
            "configured": .bool(true), "owner": .null,
            "quiet": .object(["enabled": .bool(true), "from": .string("22:00"), "to": .string("22:30")]),
            "summary": .object(["enabled": .bool(false), "at": .string("21:00")]),
            "brief": .object(["morning": .bool(false), "hours": .number(2)]),
            "templates": .array(templates),
        ])
    }

    private func tpl(_ id: String) -> JSONValue { .object(["id": .string(id), "label": .string("ok"), "text": .string("go on")]) }

    func testTimeStepsWrapAndNeverMeet() {
        XCTAssertEqual(TeleTime.shift("22:00", 30, avoiding: "22:30"), "23:00")
        XCTAssertEqual(TeleTime.shift("23:00", -30, avoiding: "22:30"), "22:00")
        XCTAssertEqual(TeleTime.shift("23:30", 30, avoiding: "00:00"), "00:30")
        XCTAssertEqual(TeleTime.shift("00:00", -30), "23:30")
        XCTAssertFalse(TeleTime.valid("25:00"))
        XCTAssertNil(TeleState(.object(["brief": .object(["morning": .bool(true), "hours": .number(3)])])).brief)
    }

    func testCleaningMatchesTheWindowsRules() {
        XCTAssertEqual(TeleTemplate.cleanLabel("  a\u{202e}b\n c\t "), "a b c")
        XCTAssertEqual(TeleTemplate.cleanText(" one\r\ntwo\r\u{0007}three\u{200b} "), "one\ntwo\nthree")
    }

    func testTimesAreSentAsPatches() async {
        let r = await SetupRig(["ccm:telegram-state": state([]), set: okReply], page: .telegram)
        let tele = r.model.telegram
        guard var q = tele.current.quiet, var b = tele.current.brief else { return XCTFail("state") }
        q.from = "23:00"
        await tele.setQuiet(q)
        b.hours = 4
        await tele.setBrief(b)
        XCTAssertEqual(r.ch.args(set), [
            [.object(["quiet": .object(["enabled": .bool(true), "from": .string("23:00"), "to": .string("22:30")])])],
            [.object(["brief": .object(["morning": .bool(false), "hours": .number(4)])])],
        ])
    }

    func testTemplatesAreBoundedAndOnlyClearedOnSuccess() async {
        let r = await SetupRig(["ccm:telegram-state": state([tpl("t1")]), set: failReply("failed")], page: .telegram)
        let tele = r.model.telegram
        tele.templateLabel = String(repeating: "a", count: 25)
        tele.templateText = "x"
        await tele.addTemplate()
        XCTAssertEqual(tele.desk.note?.key, "m4b.tele.tpl.err.label")
        tele.templateLabel = "a"
        tele.templateText = String(repeating: "x", count: 201)
        await tele.addTemplate()
        XCTAssertEqual(tele.desk.note?.key, "m4b.tele.tpl.err.text")
        XCTAssertEqual(r.ch.args(set), [])
        tele.templateText = "yes"
        await tele.addTemplate()
        XCTAssertEqual(tele.templateText, "yes")
        r.ch.fake.set(set, okReply)
        await tele.addTemplate()
        XCTAssertEqual(tele.templateText, "")
        XCTAssertEqual(r.ch.args(set).last?.first?["templates"]?.array?.map { $0["id"]?.string }, ["t1", "t2"])
        tele.templateLabel = "a"
        r.model.leaveSetup(.telegram)
        XCTAssertEqual(tele.templateLabel, "")
    }

    func testNinthTemplateIsRefused() async {
        let r = await SetupRig(["ccm:telegram-state": state((1...8).map { tpl("t\($0)") })], page: .telegram)
        let tele = r.model.telegram
        tele.templateLabel = "a"
        tele.templateText = "b"
        await tele.addTemplate()
        XCTAssertEqual(tele.desk.note?.key, "m4b.tele.tpl.err.full")
        XCTAssertEqual(r.ch.args(set), [])
    }
}
