import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureGit

@MainActor
final class GitLogSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    static func edges(_ list: [(Int, Int, Int, String)]) -> [GitGraphEdge] {
        list.map { GitGraphEdge(from: $0.0, to: $0.1, color: $0.2, half: $0.3) }
    }

    static func row(_ i: Int, _ subject: String, lane: Int, parents: Int = 1, labels: [GitLogLabel] = [], edges: [GitGraphEdge], width: Int = 2) -> GitLogRow {
        GitLogRow(
            hash: String(format: "%040x", i + 1), parents: parents, author: i % 2 == 0 ? "Jin Vu" : "Mira Ko", email: "a@b.c", time: 1_765_000_000 - i * 5_000,
            subject: subject, labels: labels, graph: GitGraphRow(lane: lane, color: lane, edges: edges, width: width)
        )
    }

    static func rows() -> [GitLogRow] {
        [
            row(0, "merge side into main", lane: 0, parents: 2, labels: [GitLogLabel(kind: "head", name: "main", text: "main"), GitLogLabel(kind: "remote", name: "origin/main", text: "origin/main")],
                edges: edges([(0, 0, 0, "top"), (0, 0, 0, "bottom"), (0, 1, 1, "bottom")])),
            row(1, "fix rail fold overflow", lane: 0, edges: edges([(0, 0, 0, "top"), (1, 1, 1, "top"), (0, 0, 0, "bottom"), (1, 1, 1, "bottom")])),
            row(2, "add side branch commit", lane: 1, labels: [GitLogLabel(kind: "local", name: "side", text: "side")], edges: edges([(0, 0, 0, "top"), (1, 1, 1, "top"), (0, 0, 0, "bottom"), (1, 1, 1, "bottom")])),
            row(3, "release v1.4", lane: 0, labels: [GitLogLabel(kind: "tag", name: "v1.4", text: "v1.4")], edges: edges([(0, 0, 0, "top"), (1, 0, 0, "top"), (0, 0, 0, "bottom")])),
            row(4, "initial commit", lane: 0, edges: edges([(0, 0, 0, "top")]), width: 1),
        ]
    }

    static func model() -> GitLogModel {
        let m = GitLogModel(repo: "/w/orrery", defaults: UserDefaults(suiteName: "gitlog-snap-\(UUID().uuidString)")!)
        m.started = true
        m.rows = rows()
        let file = GitCommitFile(path: "src/rail/fold.rs", origPath: nil, kind: "modified", added: 4, removed: 1, binary: false)
        let detail = GitCommitDetail(
            ok: true, hash: m.rows[0].hash, parents: ["a", "b"], author: "Jin Vu", email: "a@b.c", authorTime: 1_765_000_000, committer: "Jin Vu",
            commitTime: 1_765_000_000, message: "merge side into main", files: [file, GitCommitFile(path: "docs/log.md", origPath: nil, kind: "added", added: 12, removed: 0, binary: false)], truncated: false
        )
        m.snap = GitLogSnapshot(
            root: "/w/orrery", filters: GitLogFilters(), more: false, loading: false, loadingMore: false, selected: m.rows[0].hash, detail: detail, detailLoading: false,
            mode: "graph", authors: ["Jin Vu", "Mira Ko"], head: GitLogHead(branch: "main", hash: m.rows[0].hash), remotes: ["origin"],
            refs: GitLogRefs(local: [GitLogRef(ref: "refs/heads/main", name: "main")], remotes: [], tags: [], me: "Jin Vu"), count: 5, lanes: 2
        )
        m.previewOpen = false
        return m
    }

    private func host<V: View>(_ id: ThemeId, size: CGSize, @ViewBuilder _ content: () -> V) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "gitlog-\(UUID().uuidString)")!, override: id.rawValue, osReducedMotion: true)
        let root = content()
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.surface)
            .themed(store)
            .environment(\.displayScale, 2)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        let window = NSWindow(contentRect: view.frame, styleMask: [.borderless], backing: .buffered, defer: false)
        window.contentView = view
        window.appearance = view.appearance
        view.layoutSubtreeIfNeeded()
        RunLoop.main.run(until: Date().addingTimeInterval(0.1))
        view.layoutSubtreeIfNeeded()
        keep.append(window)
        return view
    }

    private var keep: [NSWindow] = []

    func testGitLog() {
        for theme in [ThemeId.orreryDark, .orreryLight] {
            let m = Self.model()
            let v = host(theme, size: CGSize(width: 980, height: 360)) { GitLogView(model: m) }
            assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: theme.rawValue)
        }
    }

    func testGraphCellDark() {
        let r = Self.rows()
        let v = host(.orreryDark, size: CGSize(width: 120, height: 5 * 24)) {
            VStack(spacing: 0) { ForEach(Array(r.enumerated()), id: \.offset) { i, row in GitGraphCell(row: row.graph, lanes: 2, head: i == 0, height: 24) } }
        }
        assertSnapshot(of: v, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: "graph")
    }
}
