import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class PlanCardSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    func host<V: View>(_ theme: ThemeId, size: CGSize, @ViewBuilder _ content: () -> V) -> NSView {
        let store = ThemeStore(defaults: SnapDefaults.make("snap"), override: theme.rawValue, osReducedMotion: true)
        let root = content()
            .padding(Space.xl)
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.surface)
            .environment(store)
            .environment(\.displayScale, 2)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        return view
    }

    static let steps = ["Read ChatView and PaneFeed", "Add PlanCard model to core-vm", "Wire TodoWrite and update_plan events", "Build Steps card in SwiftUI", "Build Changed files block", "Run tests and review"]

    func plan(done: Int, active: Bool, sub: UInt32 = 0, recap: String? = nil, stale: Bool = false, source: String = "todo") -> PlanCardModel {
        let items = Self.steps.enumerated().map { i, t in
            PlanStepDTO(text: t, status: i < done ? "done" : (i == done && active ? "active" : "pending"))
        }
        return PlanCardModel.from(PlanCardDTO(items: items, done: UInt32(done), total: 6, source: source, recap: recap, subagentsRunning: sub), id: "p", stale: stale)!
    }

    func files(_ n: Int) -> ChangedFilesModel {
        let all = [
            ChangedFileDTO(path: "apps/mac/Sources/OrreryUI/Kit/PlanCardView.swift", status: "A", added: 212, removed: 0),
            ChangedFileDTO(path: "apps/mac/Sources/FeatureWorkspace/Views/ChatView.swift", status: "M", added: 34, removed: 2),
            ChangedFileDTO(path: "apps/core/crates/core-vm/src/plan.rs", status: "A", added: 187, removed: 0),
            ChangedFileDTO(path: "apps/mac/Sources/FeatureInbox/Model/InboxBuilder.swift", status: "M", added: 18, removed: 1),
            ChangedFileDTO(path: "apps/mac/Sources/OrreryUI/Kit/LegacyPlanStub.swift", status: "D", added: 0, removed: 13),
        ]
        return ChangedFilesModel.from(Array(all.prefix(n)), id: "f")!
    }

    func snap<V: View>(_ name: String, size: CGSize, fn: String = #function, @ViewBuilder _ content: @escaping () -> V) {
        for theme in [ThemeId.orreryDark, .orreryLight] {
            assertSnapshot(of: host(theme, size: size) { content() }, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: "\(name)-\(theme.rawValue)", testName: fn)
        }
    }

    func testRunningWithSubagents() {
        snap("running", size: CGSize(width: 400, height: 330)) { PlanCardView(self.plan(done: 3, active: true, sub: 2)) }
    }

    func testCompleteWithRecap() {
        snap("complete", size: CGSize(width: 400, height: 360)) { PlanCardView(self.plan(done: 6, active: false, recap: "Done: card shows at the end of each turn.", source: "desktop")) }
    }

    func testStale() {
        snap("stale", size: CGSize(width: 400, height: 350)) { PlanCardView(self.plan(done: 3, active: true, sub: 2, stale: true)) }
    }

    func testChangedFilesCollapsedAndExpanded() {
        snap("files-collapsed", size: CGSize(width: 460, height: 230)) { ChangedFilesView(self.files(5)) }
        snap("files-expanded", size: CGSize(width: 460, height: 300)) { ChangedFilesView(self.files(5), expanded: true) }
        snap("files-few", size: CGSize(width: 460, height: 150)) { ChangedFilesView(self.files(2)) }
    }

    func testChips() {
        snap("chips", size: CGSize(width: 340, height: 60)) {
            HStack(spacing: Space.md) {
                PlanChip(PlanProgress(done: 3, total: 6))
                PlanChip(PlanProgress(done: 6, total: 6))
                PlanChip(PlanProgress(done: 3, total: 6, stale: true))
            }
        }
    }
}

final class PlanCardGeomTests: XCTestCase {
    func testMiniBarsSplit() {
        XCTAssertEqual(MiniBars.greens(added: 0, removed: 0), 0)
        XCTAssertEqual(MiniBars.greens(added: 10, removed: 0), 5)
        XCTAssertEqual(MiniBars.greens(added: 1, removed: 99), 1)
        XCTAssertEqual(MiniBars.greens(added: 99, removed: 1), 4)
        XCTAssertEqual(MiniBars.greens(added: 0, removed: 5), 0)
    }
}
