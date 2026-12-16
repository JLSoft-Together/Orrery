import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class GitDiffSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    static let diff = """
    --- a/orbit.rs
    +++ b/orbit.rs
    @@ -10,14 +10,15 @@ impl Orbit {
         let a = 1;
         let b = 2;
         let c = 3;
         let d = 4;
         let e = 5;
         let f = 6;
    -    let label = "old name";
    +    let label = "new name";
    +    let extra = 7;
         let g = 8;
         let h = 9;
         let i = 10;
         let j = 11;
         let k = 12;
         let l = 13;
         let m = 14;
    """

    static func items() -> [DiffViewItem] {
        let inline = DiffCore.inline(diff, options: DiffOptions(context: 2))
        return inline.items.enumerated().map { i, it in
            switch it.kind {
            case .gap: DiffViewItem.gap(id: it.id, hunk: it.hunk)
            case .fold: DiffViewItem.fold(id: it.id, key: it.foldKey, count: it.count)
            default:
                DiffViewItem.row(DiffViewRow(
                    line: CodeLine(
                        id: i, gutter: it.old.map(String.init) ?? "", gutter2: it.new.map(String.init) ?? "", text: it.text,
                        tone: it.kind == .added ? .added : it.kind == .removed ? .removed : .plain, wordMarks: it.marks
                    ),
                    block: it.block, firstInBlock: it.firstInBlock, rowID: it.id
                ))
            }
        }
    }

    private func host<V: View>(_ id: ThemeId, size: CGSize, @ViewBuilder _ content: () -> V) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "gitdiff-\(UUID().uuidString)")!, override: id.rawValue, osReducedMotion: true)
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

    func testGitDiffInline() {
        for theme in [ThemeId.orreryDark, .orreryLight] {
            let v = host(theme, size: CGSize(width: 560, height: 260)) {
                DiffView(Self.items(), current: 0, canRevert: true, below: { _ in EmptyView() })
            }
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }
}
