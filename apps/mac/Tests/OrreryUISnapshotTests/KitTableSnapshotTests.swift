import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

struct SnapRow: KitOutlineItem {
    let id: Int
    let title: String
    var children: [SnapRow]?
}

@MainActor
func snapLine(_ r: SnapRow) -> some View {
    HStack(spacing: Space.sm) {
        KitIcon(.file, size: .sm, tone: .tertiary)
        KitText(r.title, .body, tone: .secondary)
        Spacer(minLength: 0)
    }
    .padding(.horizontal, Space.md)
}

@MainActor
final class KitTableSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    private func mount<V: View>(_ theme: ThemeId, _ content: V) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "snap-\(UUID().uuidString)")!, override: theme.rawValue)
        let size = CGSize(width: 360, height: 220)
        let root = content
            .frame(width: size.width, height: size.height)
            .kitSurface(.surface)
            .environment(store)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let host = NSHostingView(rootView: root)
        host.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        host.frame = CGRect(origin: .zero, size: size)
        let window = NSWindow(contentRect: host.frame, styleMask: [.borderless], backing: .buffered, defer: false)
        window.contentView = host
        window.appearance = host.appearance
        host.layoutSubtreeIfNeeded()
        RunLoop.main.run(until: Date().addingTimeInterval(0.05))
        host.layoutSubtreeIfNeeded()
        keep.append(window)
        return host
    }

    private var keep: [NSWindow] = []

    private func rows(_ n: Int) -> [SnapRow] { (0..<n).map { SnapRow(id: $0, title: "src/module_\($0).rs", children: nil) } }

    func testTableDefaultAndSelected() {
        for theme in ThemeId.core {
            let plain = mount(theme, KitTable(rows(12), name: "snap-plain") { r, _ in snapLine(r) })
            assertSnapshot(of: plain, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: "default.\(theme.rawValue)")
            let picked = mount(theme, KitTable(rows(12), name: "snap-sel", selection: .constant(2)) { r, _ in snapLine(r) })
            assertSnapshot(of: picked, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: "selected.\(theme.rawValue)")
        }
    }

    func testTableEmpty() {
        for theme in ThemeId.core {
            let v = mount(theme, KitTable([SnapRow](), name: "snap-empty") { r, _ in snapLine(r) })
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testOutlineExpanded() {
        let tree = [
            SnapRow(id: 1, title: "src", children: [SnapRow(id: 2, title: "main.rs", children: nil), SnapRow(id: 3, title: "lib.rs", children: nil)]),
            SnapRow(id: 4, title: "README.md", children: nil),
        ]
        for theme in ThemeId.core {
            let v = mount(theme, KitOutline(tree, name: "snap-tree", expanded: .constant([1]), selection: .constant(2)) { r in snapLine(r) })
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }
}
