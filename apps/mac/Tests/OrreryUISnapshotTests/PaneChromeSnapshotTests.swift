import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class PaneChromeSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func host<V: View>(_ id: ThemeId, size: CGSize, @ViewBuilder _ content: () -> V) -> NSView {
        let store = ThemeStore(defaults: SnapDefaults.make("pchrome"), override: id.rawValue, osReducedMotion: true)
        let root = content()
            .padding(Space.xl)
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.canvas)
            .themed(store)
            .environment(\.displayScale, 2)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        return view
    }

    private func card() -> some View {
        PaneCard {
            HStack(spacing: 4) {
                PanePillTab("claude", active: true)
                PanePillTab("shell")
                PanePillTab("logs")
            }
        } content: {
            KitText("Pane body", .body, tone: .secondary).padding(Space.lg)
        }
        .frame(width: 260, height: 120)
    }

    private func levels() -> some View {
        HStack(spacing: Space.x3) {
            ForEach([Elevation.hairline, .raised, .floating], id: \.self) { e in
                KitText(String(describing: e), .small)
                    .padding(Space.xl)
                    .chromeElevation(e, surface: .raised, radius: Radius.card)
            }
        }
        .padding(Space.x3)
    }

    private func check(_ id: ThemeId, _ name: String, size: CGSize, fn: String = #function, _ content: () -> some View) {
        assertSnapshot(of: host(id, size: size, content), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: "\(name)-\(id.rawValue)", testName: fn)
    }

    func testPaneCard() {
        for id in [ThemeId.orreryDark, .orreryLight] { check(id, "pane-card", size: CGSize(width: 300, height: 160)) { card() } }
    }

    func testPillTab() {
        for id in [ThemeId.orreryDark, .orreryLight] {
            check(id, "pill-tab", size: CGSize(width: 260, height: 60)) {
                HStack(spacing: 4) {
                    PanePillTab("active", active: true)
                    PanePillTab("idle")
                }
            }
        }
    }

    func testNarrowTabStripClipsAndKeepsTrailing() {
        for id in [ThemeId.orreryDark, .orreryLight] {
            check(id, "tab-strip-narrow", size: CGSize(width: 340, height: 90)) {
                TabStrip {
                    ForEach(0..<6, id: \.self) { i in
                        Tab("tab \(i)", active: i == 0, groupFocused: true, onTap: {}, onClose: {}) { KitIcon(.file, size: .sm, tone: .tertiary) }
                    }
                } trailing: {
                    IconButton(.plus, label: "new") {}
                }
                .frame(width: 300)
            }
        }
    }

    func testThreeElevationLevels() {
        for id in [ThemeId.orreryDark, .orreryLight] { check(id, "elevation", size: CGSize(width: 340, height: 120)) { levels() } }
    }
}
