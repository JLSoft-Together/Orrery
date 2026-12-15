import XCTest
@testable import OrreryBridge

final class FfiChannelsTests: XCTestCase {
    func testArgsJSONIsArray() {
        XCTAssertEqual(IpcReply.argsJSON([]), "[]")
        XCTAssertEqual(IpcReply.argsJSON([.string("a"), .number(2)]), "[\"a\",2]")
    }

    func testParseFallsBackToNull() {
        XCTAssertEqual(IpcReply.parse("{\"ok\":true}"), .object(["ok": .bool(true)]))
        XCTAssertEqual(IpcReply.parse("not json"), .null)
    }

    func testNotPortedPrefixMapsToNotPorted() {
        XCTAssertEqual(ChannelError.from(text: "not ported: ccm:x"), .notPorted("ccm:x"))
    }

    func testOfflineWhenCoreFailed() async {
        let slot = CoreSlot()
        await slot.fail()
        let r = await FfiChannels(slot: slot).call("ccm:x", [])
        if case .failure(let e) = r { XCTAssertEqual(e, .offline) } else { XCTFail() }
        let ok = await FfiNoticeReply(slot: slot).send(paneKey: "p", itemId: "i", stamp: "s", text: "t")
        XCTAssertFalse(ok)
    }
}
