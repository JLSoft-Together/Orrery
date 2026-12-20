import XCTest
import AppKit
import SwiftTerm
import OrreryUI
@testable import FeatureTerminal

@MainActor
final class TermOrcaTests: XCTestCase {
    func testDefaultSizeIs14AndCaretIsBlock() {
        XCTAssertEqual(TerminalRegistry().fontSize, 14)
        XCTAssertEqual(Dim.Terminal.fontSize, 14)
        XCTAssertEqual(Dim.Terminal.lineHeight, 1.0)
        XCTAssertEqual(TerminalOptions.default.cursorStyle, .blinkBlock)
    }

    func testStoredSizeStillWins() {
        XCTAssertEqual(TerminalRegistry(fontSize: 18).fontSize, 18)
        XCTAssertEqual(TerminalRegistry(fontSize: 99).fontSize, 22)
    }

    func testLineStaysAtOneWhenNothingClips() {
        let s = TermFit.spacing(top: 10, bottom: -2, ascent: 11, descent: 3, leading: 0)
        XCTAssertEqual(s, 1.0)
    }

    func testLineGrowsToTheSmallestStepThatDoesNotClip() {
        let ascent: CGFloat = 11, descent: CGFloat = 3
        let s = TermFit.spacing(top: 13, bottom: -3, ascent: ascent, descent: descent, leading: 0)
        XCTAssertGreaterThan(s, 1.0)
        XCTAssertLessThanOrEqual(s, Dim.TermFit.maxSpacing)
        func clips(_ s: CGFloat) -> Bool {
            let natural = ceil(ascent + descent)
            let cell = ceil((ascent + descent) * s)
            let base = ceil(descent) + floor((cell - natural) / 2)
            return base + 13 > cell || base - 3 < 0
        }
        XCTAssertFalse(clips(s))
        XCTAssertTrue(clips(s - Dim.TermFit.step))
    }

    func testLineIsCappedForAbsurdGlyphs() {
        XCTAssertEqual(TermFit.spacing(top: 100, bottom: -50, ascent: 11, descent: 3, leading: 0), Dim.TermFit.maxSpacing)
    }

    func testRealFontGivesAReasonableSpacing() {
        let font = Fonts.code(size: 14, scaled: false)
        let s = TermFit.spacing(for: font)
        XCTAssertGreaterThanOrEqual(s, 1.0)
        XCTAssertLessThanOrEqual(s, Dim.TermFit.maxSpacing)
    }
}
