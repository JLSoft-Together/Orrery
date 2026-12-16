import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class ThemeSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func host(_ id: ThemeId) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "tsnap-\(UUID().uuidString)")!, override: id.rawValue, osReducedMotion: true)
        let size = CGSize(width: 260, height: 96)
        let root = VStack(alignment: .leading, spacing: Space.md) {
            KitText("Orrery 12 sessions", .bodyStrong)
            KitText("Secondary text and caption", .caption, tone: .secondary)
            HStack(spacing: Space.md) {
                KitButton("Primary", variant: .primary) {}
                Chip("waiting", icon: .idle, tone: .status(.waiting))
                Tag("tag", tone: .accent)
            }
        }
        .padding(Space.xl)
        .frame(width: size.width, height: size.height, alignment: .topLeading)
        .kitSurface(.canvas)
        .environment(store)
        .environment(\.displayScale, 2)
        .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        return view
    }

    func testEveryThemeIdAndAlias() {
        XCTAssertEqual(ThemeId.allCases.count, 28)
        for id in ThemeId.allCases {
            assertSnapshot(of: host(id), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: id.rawValue)
        }
        let expected = ["nebula": "mist-light", "aurora": "mist-light", "dawn": "orrery-light", "console-next": "graphite-light"]
        for (alias, key) in expected {
            let id = ThemeId(resolving: alias)
            XCTAssertEqual(id?.rawValue, key, alias)
            if let id { assertSnapshot(of: host(id), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: "alias-\(alias)") }
        }
    }
}
