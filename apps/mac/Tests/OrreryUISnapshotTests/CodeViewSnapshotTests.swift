import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class CodeViewSnapshotTests: XCTestCase {
    static let sample = [
        "use std::collections::HashMap;",
        "",
        "// Tiếng Việt 😀",
        "pub struct Orbit { name: String, ticks: u32 }",
        "",
        "impl Orbit {",
        "    pub fn step(&mut self, by: u32) -> Option<&str> {",
        "        /* multi-line",
        "           comment */",
        "        self.ticks += by * 42;",
        "        let label = \"xin chào 😀\";",
        "        if self.ticks > 100 { Some(label) } else { None }",
        "    }",
        "}",
    ]

    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func host<V: View>(_ id: ThemeId, size: CGSize, @ViewBuilder _ content: () -> V) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "codeview-\(UUID().uuidString)")!, override: id.rawValue, osReducedMotion: true)
        let root = content()
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.sunken)
            .themed(store)
            .environment(\.displayScale, 2)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        return view
    }

    private func view(limited: Bool) -> some View {
        let lines = limited ? [String(repeating: "a", count: 400_001)] : Self.sample
        let engine = CodeSyntax(lines: lines, path: "orbit.rs")
        let code = lines.enumerated().map { CodeLine(id: $0.offset, gutter: String($0.offset + 1), text: limited ? "plain text line" : $0.element) }
        var v = CodeView(code, style: CodeLineStyle(wrap: false, syntax: engine))
        v.hideWhenShort = false
        v.preset = MinimapModel.bands(code.map { MinimapRow(length: $0.text.utf16.count) })
        return v
    }

    func testCodeViewSyntax() {
        for theme in [ThemeId.orreryDark, .orreryLight] {
            assertSnapshot(of: host(theme, size: CGSize(width: 520, height: 300)) { view(limited: false) }, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testCodeViewPlainNotice() {
        for theme in [ThemeId.orreryDark, .orreryLight] {
            assertSnapshot(of: host(theme, size: CGSize(width: 520, height: 140)) { view(limited: true) }, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }
}

@MainActor
final class CodeEditorSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func host(_ id: ThemeId, text: String, size: CGSize) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "editor-snap-\(UUID().uuidString)")!, override: id.rawValue, osReducedMotion: true)
        let model = CodeEditorModel()
        model.setText(text, path: "orbit.rs")
        let root = CodeEditor(model)
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.sunken)
            .themed(store)
            .environment(\.displayScale, 2)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        model.core.apply(palette: store.palette)
        model.core.afterEdit()
        view.layoutSubtreeIfNeeded()
        return view
    }

    func testEditorSyntax() {
        let text = CodeViewSnapshotTests.sample.joined(separator: "\n")
        for theme in [ThemeId.orreryDark, .orreryLight] {
            assertSnapshot(of: host(theme, text: text, size: CGSize(width: 520, height: 300)), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testEditorLongShowsMinimap() {
        let text = (0..<200).map { "let value\($0) = \($0) * 2;" }.joined(separator: "\n")
        for theme in [ThemeId.orreryDark, .orreryLight] {
            assertSnapshot(of: host(theme, text: text, size: CGSize(width: 520, height: 240)), as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }
}
