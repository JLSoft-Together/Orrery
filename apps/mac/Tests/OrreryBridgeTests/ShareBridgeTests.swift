import XCTest
@testable import OrreryBridge

final class ShareBridgeTests: XCTestCase {
    func testMaskHidesUserNameInPathAndEmail() {
        let out = ShareMask.text("/Users/jin/work and jin@example.com")
        XCTAssertFalse(out.contains("jin@example.com"))
        XCTAssertFalse(out.contains("/Users/jin/"))
    }

    func testMaskLeavesPlainText() {
        XCTAssertEqual(ShareMask.text("hello world"), "hello world")
    }

    func testAccountChipMenusDecodeAndPickState() {
        let list: JSONValue = .object([
            "claude": .object([
                "pick": .string("auto"),
                "list": .array([
                    .object(["id": .string("system"), "email": .string("a@x.com"), "loggedIn": .bool(true), "homeKey": .string("h1")]),
                    .object(["id": .string("acc2"), "email": .string("b@x.com"), "loggedIn": .bool(true), "homeKey": .string("h2")]),
                ]),
            ]),
            "codex": .object(["pick": .string("auto"), "list": .array([])]),
        ])
        let menus = AccountChips.menus(list: list)
        XCTAssertEqual(menus.map(\.provider), ["claude", "codex"])
        let claude = menus[0]
        XCTAssertTrue(claude.visible)
        XCTAssertEqual(claude.rows.count, 2)
        XCTAssertFalse(menus[1].visible)
    }

    func testAccountChipMenusBadJSONIsEmpty() {
        XCTAssertTrue(AccountChips.menus(list: .null).allSatisfy { !$0.visible })
    }
}
