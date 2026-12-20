import AppKit
import XCTest
@testable import FeatureTerminal

final class TermFitCacheTests: XCTestCase {
    func testSameFontAndSizeIsComputedOnce() {
        let font = NSFont.monospacedSystemFont(ofSize: 13.37, weight: .regular)
        let before = TermFit.computed
        let a = TermFit.cachedSpacing(for: font)
        let b = TermFit.cachedSpacing(for: font)
        XCTAssertEqual(a, b)
        XCTAssertEqual(TermFit.computed, before + 1)
        _ = TermFit.cachedSpacing(for: NSFont.monospacedSystemFont(ofSize: 17.37, weight: .regular))
        XCTAssertEqual(TermFit.computed, before + 2)
    }
}
