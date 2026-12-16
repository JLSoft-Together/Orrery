import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class KitGeomSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func host<V: View>(_ theme: ThemeId, size: CGSize, @ViewBuilder _ content: () -> V) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "kgeom-\(UUID().uuidString)")!, override: theme.rawValue, osReducedMotion: true)
        let root = content()
            .padding(Space.xl)
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.surface)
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

    func testQr() {
        for theme in ThemeId.core {
            let v = host(theme, size: CGSize(width: 260, height: 300)) {
                KitQR("orrery://pair?code=abc123", name: "pair", label: "Scan to pair")
            }
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testMarkdown() {
        let src = "# Title\n\nHello **bold** *italic* `code` and [a link](https://orrery.dev).\n\n- first\n- second\n\n```rs\nlet a = 1;\n```\n\n| Name | Value |\n|---|---|\n| alpha | 1 |\n| beta | 22 |\n\n> quoted\n\n---\n"
        for theme in ThemeId.core {
            let v = host(theme, size: CGSize(width: 380, height: 430)) {
                KitMarkdown(src, name: "doc")
            }
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testChartsAndSmall() {
        let spec = KitChartSpec(width: 300, height: 120, kind: .line, categories: ["Mon", "Tue", "Wed", "Thu", "Fri"], series: [[1, 4, 2, 5, 3], [2, 2, 3, 1, 4]])
        let bars = KitChartSpec(width: 300, height: 120, kind: .bar, categories: ["Mon", "Tue", "Wed", "Thu", "Fri"], series: [[1, 4, 2, 5, 3]])
        for theme in ThemeId.core {
            let v = host(theme, size: CGSize(width: 340, height: 520)) {
                VStack(alignment: .leading, spacing: Space.xl) {
                    KitChart(name: "line", spec: spec, seriesNames: ["a", "b"], showTable: true)
                    KitChart(name: "bar", spec: bars)
                    HStack(spacing: Space.xl) {
                        KitSparkline(name: "spark", values: [1, 3, 2, 5, 4], width: 80, height: 24)
                        KitGauge(name: "ok", value: 30, max: 100, width: 60)
                        KitGauge(name: "warn", value: 75, max: 100, width: 60)
                        KitGauge(name: "crit", value: 95, max: 100, width: 60)
                    }
                    KitHeatmap(name: "heat", values: [0, 1, 2, 3, 4, 2, 1, 0, 3, 4, 1, 2], columns: 6)
                }
            }
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }
}
