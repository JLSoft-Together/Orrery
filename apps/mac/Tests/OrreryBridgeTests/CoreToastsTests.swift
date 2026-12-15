import XCTest
@testable import OrreryBridge

final class CoreToastsTests: XCTestCase {
    private let payload = """
    {"toasts":[
      {"id":"brk-1","timeoutMs":6000,"input":{"kind":"break","text":"Take a break","actions":[{"id":"snooze","label":"Snooze 10 min","primary":true},{"id":"skip","label":"Skip"}]}},
      {"id":"bad-2","input":{"kind":"no-such-kind","text":"x"}},
      {"id":"inf-3","input":{"kind":"info","text":"Saved","title":"Done","detail":""}},
      {"input":{"kind":"info","text":"no id"}},
      {"id":"pf-4","input":{"kind":"phoneFail","text":"Phone offline","detail":"relay"}}
    ]}
    """

    func testParseKeepsReadableToastsInOrder() {
        let rows = CoreToasts.parse(payload)
        XCTAssertEqual(rows.map(\.id), ["brk-1", "inf-3", "pf-4"])
        XCTAssertEqual(rows.map(\.kind), [.break, .info, .phoneFail])
    }

    func testActionsKeepPrimaryFlag() {
        let first = CoreToasts.parse(payload)[0]
        XCTAssertEqual(first.actions, [CoreToastAction(id: "snooze", label: "Snooze 10 min", primary: true), CoreToastAction(id: "skip", label: "Skip")])
    }

    func testEmptyTitleAndDetailBecomeNil() {
        let rows = CoreToasts.parse(payload)
        XCTAssertEqual(rows[1].title, "Done")
        XCTAssertNil(rows[1].detail)
        XCTAssertEqual(rows[2].detail, "relay")
        XCTAssertNil(rows[2].title)
    }

    func testGarbageIsEmpty() {
        XCTAssertTrue(CoreToasts.parse("").isEmpty)
        XCTAssertTrue(CoreToasts.parse("{}").isEmpty)
        XCTAssertTrue(CoreToasts.parse("{\"toasts\":\"x\"}").isEmpty)
    }

    func testEventNameMatchesTheCore() {
        XCTAssertEqual(CoreToasts.event, "ccm:toasts")
    }

    func testPortOnAFailedSlotDropsOpsWithoutCrashing() async {
        let slot = CoreSlot()
        await slot.fail()
        let port = FfiToastPort(slot: slot)
        port.dismiss("a")
        port.hold("a", true)
        port.act("a", "x")
    }
}
