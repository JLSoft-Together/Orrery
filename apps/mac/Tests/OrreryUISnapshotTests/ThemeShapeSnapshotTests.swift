import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class ThemeShapeSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    static var legacyIds: [ThemeId] {
        ThemeCatalog.variants.filter { $0.kind == "legacy" }.map { ThemeId(known: $0.key) }
    }

    private func sample(_ store: ThemeStore) -> some View {
        let p = store.palette
        let s = store.shape
        return VStack(alignment: .leading, spacing: Space.md) {
            Card {
                KitText("Monitor card", .bodyStrong)
                KitText("3 sessions", .caption, tone: .secondary)
            }
            HStack(spacing: Space.xs) {
                ForEach(0..<3, id: \.self) { i in
                    KitText("Tab \(i)", .small, tone: i == 0 ? .primary : .secondary)
                        .padding(.horizontal, Space.lg)
                        .frame(height: s.tab)
                        .background(i == 0 ? p.selected.color : .clear, in: s.control)
                }
            }
            HStack {
                KitText("Pane head", .small, tone: .secondary).shapeLabel()
                Spacer()
                Chip("waiting", icon: .idle, tone: .status(.waiting))
            }
            .padding(.horizontal, Space.lg)
            .frame(height: s.paneHead)
            .background(p.raised.color, in: s.card)
            Panel(surface: .raised, elevation: .floating, radius: s.radiusWindow) {
                KitText("Dialog", .body)
            }
        }
    }

    private func host(_ id: ThemeId) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "tshape-\(UUID().uuidString)")!, override: id.rawValue, osReducedMotion: true)
        let size = CGSize(width: 300, height: 250)
        let root = sample(store)
            .padding(Space.xl)
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.canvas)
            .environment(store)
            .environment(\.shape, store.shape)
            .environment(\.displayScale, 2)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        return view
    }

    func testEveryLegacyThemeShape() {
        XCTAssertEqual(Self.legacyIds.count, 15)
        for id in Self.legacyIds {
            assertSnapshot(of: host(id), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: id.rawValue)
        }
    }

    func testFrameThemesForComparison() {
        for id in ThemeId.core {
            assertSnapshot(of: host(id), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: id.rawValue)
        }
    }
}
