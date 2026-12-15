import XCTest
import OrreryBridge
@testable import OrreryUI

final class KitTests: XCTestCase {
    func testShortcutDisplayAndRegistry() {
        XCTAssertEqual(Shortcut("k", .command).display, "⌘K")
        XCTAssertEqual(Shortcut(".", .control).display, "⌃.")
        XCTAssertEqual(Shortcut("z", [.command, .shift]).display, "⇧⌘Z")
        let keys = CommandId.allCases.compactMap(\.shortcut)
        XCTAssertEqual(Set(keys).count, keys.count)
        for c in CommandId.allCases { XCTAssertNotEqual(L.s(c.titleKey), c.titleKey) }
    }

    func testStatusIconsAreDistinct() {
        let icons = SessionStatus.allCases.filter { $0 != .stale }.map { Icon.status($0) }
        XCTAssertEqual(Set(icons).count, icons.count)
        XCTAssertEqual(Set(Icon.allCases.map(\.rawValue)).count, Icon.allCases.count)
    }

    func testToneAndSurfaceResolveFromPalette() {
        let p = ThemeId.orreryDark.palette
        XCTAssertEqual(Tone.status(.error).rgba(p), p.error)
        XCTAssertEqual(Tone.primary.rgba(p), p.ink)
        XCTAssertEqual(Surface.chrome.rgba(p), p.chrome)
        XCTAssertEqual(Surface.clear.rgba(p).a, 0)
    }

    func testTreeIndentAlignsGuidesToChevrons() {
        XCTAssertGreaterThanOrEqual(Space.treeIndent, 10)
        XCTAssertLessThanOrEqual(Space.treeIndent, 12)
        XCTAssertEqual(TreeMetrics.chevronX(depth: 4) - TreeMetrics.chevronX(depth: 0), 4 * Space.treeIndent)
        for d in 1...4 { XCTAssertEqual(TreeMetrics.guideX(level: d - 1) + Size.seam / 2, TreeMetrics.chevronX(depth: d - 1)) }
        XCTAssertGreaterThanOrEqual(Size.foldSlot, IconSize.xs.rawValue + 4)
        XCTAssertGreaterThanOrEqual(Size.row, 28)
    }

    func testExtraHidesBeforeTitleTruncates() {
        XCTAssertTrue(TreeMetrics.showsExtra(title: 100, extra: 40, trailing: 20, width: 172, spacing: 6))
        XCTAssertFalse(TreeMetrics.showsExtra(title: 100, extra: 40, trailing: 20, width: 171, spacing: 6))
        XCTAssertFalse(TreeMetrics.showsExtra(title: 10, extra: 0, trailing: 20, width: 500, spacing: 6))
    }

    func testPaletteFilter() {
        let items = ["New Shell", "Split Right", "Theme Galaxy"]
        XCTAssertEqual(PaletteFilter.filter(items, query: "sh ne") { $0 }, ["New Shell"])
        XCTAssertEqual(PaletteFilter.filter(items, query: "") { $0 }.count, 3)
    }
}
