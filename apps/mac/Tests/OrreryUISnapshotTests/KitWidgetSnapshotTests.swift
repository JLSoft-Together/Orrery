import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class KitWidgetSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    func host<V: View>(_ theme: ThemeId, size: CGSize, @ViewBuilder _ content: () -> V) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "snap-\(UUID().uuidString)")!, override: theme.rawValue)
        let root = content()
            .padding(Space.xl)
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.surface)
            .environment(store)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        return view
    }

    func controls() -> some View {
        VStack(alignment: .leading, spacing: Space.xl) {
            HStack(spacing: Space.x3) {
                KitCheckbox("Off", id: "a", state: .constant(.off))
                KitCheckbox("On", id: "b", state: .constant(.on))
                KitCheckbox("Mixed", id: "c", state: .constant(.mixed))
                KitCheckbox("Disabled", id: "d", state: .constant(.on)).disabled(true)
            }
            KitRadioGroup("Mode", id: "mode", options: [(0, "Grid"), (1, "List"), (2, "Lanes")], selection: .constant(1))
            KitSlider("Size", id: "size", value: .constant(14), range: 10...22).frame(width: 220)
            HStack(spacing: Space.md) {
                KitSelect("Model", id: "model", placeholder: "Pick a model", options: [SelectOption("o", "opus")], selection: .constant("o")).frame(width: 160)
                KitSelect("Empty", id: "empty", placeholder: "Pick a model", options: [], selection: .constant(nil)).frame(width: 160)
            }
            HStack(spacing: Space.md) {
                Segmented([(0, "Day"), (1, "Week"), (2, "Month")], selection: .constant(1), disabled: [2])
                TooltipBubble(text: "Close tab", keys: "⌘W")
            }
            WizardSteps(["Pair", "Verify", "Done"], current: 1, id: "pair")
            KitAccordion("Advanced", id: "adv", isExpanded: .constant(true)) { KitText("Hidden when collapsed", .small, tone: .secondary) }
            KeyCapture("Palette", id: "palette", value: Shortcut("k", .command)) { _ in }
            KitTextArea("Write a prompt", text: .constant("Line one\nLine two"), id: "snap") {}.frame(width: 320)
        }
    }

    func testControlsGallery() {
        for theme in ThemeId.core {
            assertSnapshot(of: host(theme, size: CGSize(width: 520, height: 600)) { controls() }, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testColorPickerAndZoom() {
        for theme in ThemeId.core {
            let v = host(theme, size: CGSize(width: 300, height: 340)) {
                KitColorPicker("Accent", id: "accent", color: .constant(HSVColor(hex: "#3b82f6")!))
            }
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testTreeAndSideSheet() {
        let roots = [
            KitTreeNode("src", "src", icon: .folder, children: [KitTreeNode("a", "main.rs", icon: .file), KitTreeNode("b", "lib.rs", icon: .file)]),
            KitTreeNode("readme", "README.md", icon: .file),
        ]
        for theme in ThemeId.core {
            let v = host(theme, size: CGSize(width: 520, height: 220)) {
                HStack(alignment: .top, spacing: Space.xl) {
                    KitTree("Files", id: "files", roots: roots, selection: .constant("a"), expanded: .constant(["src"])).frame(width: 200, height: 160)
                    SideSheet(id: "tools", title: "Session tools", width: 260, close: {}) { KitText("Body", .small).padding(Space.xl) }.frame(width: 280, height: 160)
                }
            }
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }
}
