import XCTest
import SwiftTerm
import OrreryBridge
@testable import FeatureTerminal

final class TermAnchorParityTests: XCTestCase {
    func cell(_ t: String, _ w: Int = 1) -> TerminalCellSnapshot {
        TerminalCellSnapshot(text: t, width: w, attribute: .empty)
    }

    func swiftHash(_ cells: [TerminalCellSnapshot]) -> UInt64 {
        TermAnchorTools.live.hash(TerminalContentRowSnapshot(absoluteRow: 0, cells: cells).text)
    }

    func rustHash(_ s: String) -> UInt64 {
        TermAnchorBridge.hash(s)
    }

    func testCjkWideCellsMatchRust() {
        let cells = [cell("日", 2), cell("", 0), cell("本", 2), cell("", 0), cell("x"), cell("")]
        XCTAssertEqual(swiftHash(cells), rustHash("日本x"))
    }

    func testEmojiMatchesRust() {
        let cells = [cell("a"), cell("👍🏽", 2), cell("", 0), cell("b"), cell("")]
        XCTAssertEqual(swiftHash(cells), rustHash("a👍🏽b"))
    }

    func testTabCellMatchesRustOnlyAfterNormalising() {
        let cells = [cell("a"), cell("\t"), cell("b"), cell("")]
        let raw = TerminalContentRowSnapshot(absoluteRow: 0, cells: cells).text
        XCTAssertNotEqual(rustHash(raw), rustHash("a b"))
        XCTAssertEqual(swiftHash(cells), rustHash("a b"))
    }

    func testTrailingSpacesAndBlankCellsIgnored() {
        let cells = [cell("l"), cell("s"), cell(" "), cell(" "), cell(""), cell("")]
        XCTAssertEqual(swiftHash(cells), rustHash("ls"))
        XCTAssertEqual(swiftHash(cells), rustHash("ls   "))
    }

    func testInteriorBlankCellIsSpace() {
        let cells = [cell("a"), cell(""), cell("b"), cell("")]
        XCTAssertEqual(swiftHash(cells), rustHash("a b"))
    }
}
