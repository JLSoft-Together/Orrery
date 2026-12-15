import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class KitSnapshotTests: XCTestCase {
    static let size = CGSize(width: 520, height: 420)

    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    func host<V: View>(_ theme: ThemeId, size: CGSize = KitSnapshotTests.size, @ViewBuilder _ content: () -> V) -> NSView {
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

    func gallery() -> some View {
        VStack(alignment: .leading, spacing: Space.xl) {
            HStack(spacing: Space.md) {
                KitButton("Primary", variant: .primary) {}
                KitButton("Secondary", icon: .codex) {}
                KitButton("Ghost", variant: .ghost) {}
                KitButton("Danger", variant: .danger) {}
            }
            HStack(spacing: Space.md) {
                ForEach([SessionStatus.working, .waiting, .idle, .done, .error], id: \.self) { StatusBadge($0) }
            }
            HStack(spacing: Space.md) {
                Chip("Chip", icon: .branch)
                Tag("tag")
                Tag("M", tone: .status(.waiting), mono: true)
                Tag("A", tone: .status(.done), mono: true)
                KeyHint(Shortcut("k", .command))
                CountBadge(3)
                ToneChip("2 waiting", icon: .waiting, tone: .status(.waiting))
            }
            ListRow("src/rail/fold.rs", depth: 1, fold: true, selected: true, onTap: {}) {
                KitIcon(.file, size: .sm, tone: .tertiary)
            } trailing: {
                Tag("worktree")
            }
            Card(tint: .status(.done)) {
                KitText("Done with changes", .bodyStrong, tone: .status(.done))
                CodeBlock("4 files  +31 -9")
            }
            SettingsRow("Terminal font size", detail: "Applies to open terminals too.") {
                KitStepper("size", value: 13, range: 10...22) { _ in }
            }
        }
    }

    func codeLines() -> some View {
        let rows = DiffParse.rows("@@ -1,3 +1,4 @@\n ctx line\n-removed line\n+added line\n+second added\n context")
        let lines = rows.map { r in
            CodeLine(id: r.id, gutter: r.oldLine.map(String.init) ?? "", gutter2: r.newLine.map(String.init) ?? "", text: r.text,
                     tone: r.kind == .added ? .added : r.kind == .removed ? .removed : r.kind == .hunk ? .hunk : .plain,
                     marks: r.kind == .added ? [0..<5] : [])
        }
        return CodeLines(lines, twoGutters: true).frame(height: 160)
    }

    func testKitGallery() {
        for theme in ThemeId.allCases {
            assertSnapshot(of: host(theme) { gallery() }, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testCodeLines() {
        for theme in ThemeId.allCases {
            assertSnapshot(of: host(theme, size: CGSize(width: 420, height: 200)) { codeLines() }, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func syntaxAndNotes() -> some View {
        let src = ["struct Fold {", "    let id: String = \"rail\" // key", "    func toggle() -> Bool { true }", "}"]
        let states = SyntaxTokenizer.states(src, .swift)
        let lines = src.enumerated().map { CodeLine(id: $0.offset, gutter: String($0.offset + 1), text: $0.element, state: states[$0.offset]) }
        return VStack(alignment: .leading, spacing: Space.md) {
            CodeLines(lines, style: CodeLineStyle(language: .swift), selection: 1...2, onSelect: { _, _ in }) { _ in EmptyView() }
                .frame(height: 100)
                .kitSurface(.sunken)
            InlineNote("Pasted 2 notes into Claude, press Enter there to send", icon: .done) {}
            ConfirmCard(.discard, title: "Discard this hunk?", message: "This cannot be undone.", preview: ["-old", "+new"], confirmTitle: "Discard", confirm: {}, cancel: {})
                .frame(height: 260)
        }
    }

    func testSyntaxNotesAndConfirm() {
        for theme in ThemeId.allCases {
            assertSnapshot(of: host(theme, size: CGSize(width: 680, height: 440)) { syntaxAndNotes() }, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func buttonStates() -> some View {
        let variants: [(ButtonVariant, String)] = [(.primary, "Primary"), (.secondary, "Secondary"), (.ghost, "Ghost"), (.danger, "Danger")]
        return VStack(alignment: .leading, spacing: Space.md) {
            ForEach(variants, id: \.1) { variant, name in
                HStack(spacing: Space.md) {
                    ControlFace(variant: variant) { KitText(name, .smallStrong, tone: variant == .secondary || variant == .ghost ? .primary : .inverse) }
                    ControlFace(variant: variant, hovered: true) { KitText("Hover", .smallStrong, tone: variant == .secondary || variant == .ghost ? .primary : .inverse) }
                    ControlFace(variant: variant, pressed: true) { KitText("Pressed", .smallStrong, tone: variant == .secondary || variant == .ghost ? .primary : .inverse) }
                    ControlFace(variant: variant, ring: true) { KitText("Focus", .smallStrong, tone: variant == .secondary || variant == .ghost ? .primary : .inverse) }
                    ControlFace(variant: variant) { KitText("Disabled", .smallStrong, tone: .tertiary) }.disabled(true)
                }
            }
            HStack(spacing: Space.md) {
                IconButton(.refresh, label: "Refresh") {}
                KitMenuButton("Branch", icon: .branch, entries: [MenuEntry(id: "a", title: "main", icon: .branch) {}])
                MenuButton(.more, label: "More", entries: [MenuEntry(id: "a", title: "Close", icon: .close) {}])
                FilterChip("All", count: 3, selected: true) {}
                FilterChip("Waiting", count: 1, selected: false) {}
                TitleHint(Shortcut("k", .command), label: "Commands") {}
            }
            HStack(spacing: Space.md) {
                Segmented([(0, "Grid"), (1, "List"), (2, "Lanes")], selection: .constant(1))
                Tab("session", active: true, groupFocused: true, onTap: {}, onClose: {}) { StatusIcon(.working) }
                Tab("shell", active: false, groupFocused: true, onTap: {}, onClose: {}) { EmptyView() }
                Chip("Chip", icon: .branch)
                Tag("tag")
                KeyHint(Shortcut("j", .command))
                ToneChip("2 waiting", icon: .waiting, tone: .status(.waiting))
            }
            MenuField(.model, value: "opus", hint: "⌥M", entries: [MenuEntry(id: "o", title: "opus", icon: .model) {}])
        }
    }

    func testButtonStates() {
        for theme in ThemeId.allCases {
            assertSnapshot(of: host(theme, size: CGSize(width: 760, height: 330)) { buttonStates() }, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testGalaxyStaysPureBlack() {
        let view = host(.galaxy, size: CGSize(width: 40, height: 40)) { Color.clear }
        let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds)!
        view.cacheDisplay(in: view.bounds, to: rep)
        let c = rep.colorAt(x: 20, y: 20)!.usingColorSpace(.sRGB)!
        XCTAssertEqual(c.redComponent, 0, accuracy: 0.01)
        XCTAssertEqual(c.greenComponent, 0, accuracy: 0.01)
        XCTAssertEqual(c.blueComponent, 0, accuracy: 0.01)
    }
}
