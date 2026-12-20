import XCTest
import SwiftUI
@testable import OrreryUI

final class DimGitTokenTests: XCTestCase {
    func testDiffThreeLevelsOrderedAndFromTokens() {
        for dark in [false, true] {
            for side in [DiffSide.added, .removed] {
                let bg = Dim.DiffAlpha.value(side, .background, dark: dark)
                let gutter = Dim.DiffAlpha.value(side, .gutter, dark: dark)
                let word = Dim.DiffAlpha.value(side, .word, dark: dark)
                XCTAssertGreaterThan(gutter, bg)
                XCTAssertGreaterThan(word, 0)
                XCTAssertNotEqual(bg, gutter)
            }
        }
        XCTAssertEqual(Dim.DiffAlpha.value(.added, .background, dark: false), 0.13)
        XCTAssertEqual(Dim.DiffAlpha.value(.removed, .background, dark: true), 0.18)
        XCTAssertEqual(Dim.DiffAlpha.value(.added, .gutter, dark: true), 0.30)
        XCTAssertEqual(Dim.DiffAlpha.value(.removed, .gutter, dark: false), 0.22)
        XCTAssertEqual(Dim.DiffAlpha.value(.added, .word, dark: false), 0.15)
        XCTAssertEqual(Dim.DiffAlpha.value(.removed, .word, dark: true), 0.20)
    }

    func testCodeRowIs19ForDiff() {
        XCTAssertEqual(Dim.CodeView.row, 19)
        XCTAssertEqual(SplitDiffMetrics.rowHeight, 19)
        XCTAssertEqual(DiffViewMetrics.actionWidth, 19)
    }

    func testFileRowAndTree() {
        XCTAssertEqual(Dim.FileRow.height, 26)
        XCTAssertEqual(Dim.FileRow.icon, 12)
        XCTAssertEqual(Dim.FileRow.indent, 10)
        XCTAssertEqual(Space.treeIndent, Dim.FileRow.indent)
        XCTAssertEqual(IconSize.md.rawValue, Dim.FileRow.icon)
        XCTAssertEqual(ListRowStyle.files.height, 26)
        XCTAssertEqual(ListRowStyle.files.radius, 6)
        XCTAssertEqual(ListRowStyle.standard.height, Size.row)
    }

    func testScopeChipMeasures() {
        XCTAssertEqual(Dim.ScopeChip.height, 24)
        XCTAssertEqual(Dim.ScopeChip.text, 11)
        XCTAssertEqual(Dim.ScopeChip.radius, 6)
        XCTAssertEqual(Dim.ScopeChip.padX, 6)
        XCTAssertEqual(TypeStyle.caption.spec.size, Dim.ScopeChip.text)
    }
}
