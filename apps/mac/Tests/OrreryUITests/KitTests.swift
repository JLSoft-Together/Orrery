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

    func testPaletteFilter() {
        let items = ["New Shell", "Split Right", "Theme Galaxy"]
        XCTAssertEqual(PaletteFilter.filter(items, query: "sh ne") { $0 }, ["New Shell"])
        XCTAssertEqual(PaletteFilter.filter(items, query: "") { $0 }.count, 3)
    }
}
