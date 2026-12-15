import XCTest
import AppKit
@testable import OrreryUI

final class Round7KitTests: XCTestCase {
    let scopes = [PaletteScope(id: "all", title: "All"), PaletteScope(id: "sessions", title: "S", prefix: "@"), PaletteScope(id: "commands", title: "C", prefix: ">")]

    func testPrefixSwitchesScope() {
        XCTAssertEqual(PaletteScope.parse("@ rail", scopes: scopes).scope, "sessions")
        XCTAssertEqual(PaletteScope.parse("@ rail", scopes: scopes).rest, "rail")
        XCTAssertNil(PaletteScope.parse("rail", scopes: scopes).scope)
    }

    func testCycleWraps() {
        XCTAssertEqual(PaletteScope.cycle("commands", in: scopes, by: 1), "all")
        XCTAssertEqual(PaletteScope.cycle("all", in: scopes, by: -1), "commands")
    }

    func testFieldKeysWithModifiers() {
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.insertNewline(_:)), flags: .command), .altSubmit)
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.insertNewline(_:))), .submit)
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.deleteBackward(_:)), flags: .shift), .forget)
        XCTAssertNil(FieldKey.from(#selector(NSResponder.deleteBackward(_:))))
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.moveLeft(_:))), .left)
        XCTAssertEqual(FieldKey.from(#selector(NSResponder.insertTab(_:))), .tab)
    }

    func testFilterFoldsDiacritics() {
        XCTAssertEqual(PaletteFilter.filter(["Đăng nhập", "Other"], query: "dang") { $0 }, ["Đăng nhập"])
    }
}
