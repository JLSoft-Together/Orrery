import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class GeistDefaultSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func host(_ id: ThemeId) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "geist-\(UUID().uuidString)")!, override: id.rawValue, osReducedMotion: true)
        let size = CGSize(width: 300, height: 120)
        let root = VStack(alignment: .leading, spacing: Space.md) {
            KitText("Orrery 12 sessions", .bodyStrong)
            KitText("Secondary text and caption", .caption, tone: .secondary)
            Text("let id = 42; print(id)").font(Font(Fonts.code(size: 12)))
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

    func testNeutralThemesWithGeistDefaults() {
        for id in [ThemeId.neutralLight, .neutralDark] {
            let store = ThemeStore(defaults: UserDefaults(suiteName: "geist-\(UUID().uuidString)")!, override: id.rawValue)
            XCTAssertEqual(store.uiFontId, "geist")
            XCTAssertEqual(store.codeFontId, "geist-mono")
            assertSnapshot(of: host(id), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: id.rawValue)
        }
    }
}
