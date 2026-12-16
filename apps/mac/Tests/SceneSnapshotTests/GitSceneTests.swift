import XCTest
import SwiftUI
@testable import OrreryBridge
@testable import OrreryUI
@testable import FeatureGit

@MainActor
final class GitSceneTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
    }

    private static func edges(_ list: [(Int, Int, Int, String)]) -> [GitGraphEdge] {
        list.map { GitGraphEdge(from: $0.0, to: $0.1, color: $0.2, half: $0.3) }
    }

    private static func row(_ i: Int, _ subject: String, lane: Int, parents: Int = 1, labels: [GitLogLabel] = [], edges: [GitGraphEdge], width: Int = 2) -> GitLogRow {
        GitLogRow(
            hash: String(format: "%040x", i + 1), parents: parents, author: i % 2 == 0 ? "Jin Vu" : "Mira Ko", email: "a@b.c", time: 1_765_000_000 - i * 5_000,
            subject: subject, labels: labels, graph: GitGraphRow(lane: lane, color: lane, edges: edges, width: width)
        )
    }

    private static func logModel() -> GitLogModel {
        let m = GitLogModel(repo: "/w/orrery", defaults: UserDefaults(suiteName: "scene-gl-\(UUID().uuidString)")!)
        m.started = true
        let both = edges([(0, 0, 0, "top"), (1, 1, 1, "top"), (0, 0, 0, "bottom"), (1, 1, 1, "bottom")])
        m.rows = [
            row(0, "merge side into main", lane: 0, parents: 2, labels: [GitLogLabel(kind: "head", name: "main", text: "main"), GitLogLabel(kind: "remote", name: "origin/main", text: "origin/main")], edges: edges([(0, 0, 0, "top"), (0, 0, 0, "bottom"), (0, 1, 1, "bottom")])),
            row(1, "fix rail fold overflow", lane: 0, edges: both),
            row(2, "add side branch commit", lane: 1, labels: [GitLogLabel(kind: "local", name: "side", text: "side")], edges: both),
            row(3, "release v1.4", lane: 0, labels: [GitLogLabel(kind: "tag", name: "v1.4", text: "v1.4")], edges: edges([(0, 0, 0, "top"), (1, 0, 0, "top"), (0, 0, 0, "bottom")])),
            row(4, "initial commit", lane: 0, edges: edges([(0, 0, 0, "top")]), width: 1),
        ]
        let files = [
            GitCommitFile(path: "src/rail/fold.rs", origPath: nil, kind: "modified", added: 4, removed: 1, binary: false),
            GitCommitFile(path: "docs/log.md", origPath: nil, kind: "added", added: 12, removed: 0, binary: false),
        ]
        let detail = GitCommitDetail(
            ok: true, hash: m.rows[0].hash, parents: ["a", "b"], author: "Jin Vu", email: "a@b.c", authorTime: 1_765_000_000, committer: "Jin Vu",
            commitTime: 1_765_000_000, message: "merge side into main", files: files, truncated: false
        )
        m.snap = GitLogSnapshot(
            root: "/w/orrery", filters: GitLogFilters(), more: false, loading: false, loadingMore: false, selected: m.rows[0].hash, detail: detail, detailLoading: false,
            mode: "graph", authors: ["Jin Vu", "Mira Ko"], head: GitLogHead(branch: "main", hash: m.rows[0].hash), remotes: ["origin"],
            refs: GitLogRefs(local: [GitLogRef(ref: "refs/heads/main", name: "main")], remotes: [], tags: [], me: "Jin Vu"), count: 5, lanes: 2
        )
        m.previewOpen = false
        return m
    }

    func testGitLog() async {
        await SceneHarness.run(SceneSpec(id: "git-log", longText: true)) { _, _ in
            GitLogView(model: Self.logModel())
        }
    }

    private static let diff = """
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

    private static func diffItems() -> [DiffViewItem] {
        DiffCore.inline(diff, options: DiffOptions(context: 2)).items.enumerated().map { i, it in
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

    func testDiff() async {
        await SceneHarness.run(SceneSpec(id: "git-diff")) { _, _ in
            DiffView(Self.diffItems(), current: 0, canRevert: true, below: { _ in EmptyView() })
                .kitSurface(.sunken)
        }
    }
}
