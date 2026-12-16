import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureGit

final class FixedDiffGit: GitSource, @unchecked Sendable {
    let text: String
    private let lock = NSLock()
    private var log: [String] = []
    var writes: [String] { lock.withLock { log } }

    init(_ text: String) { self.text = text }

    func status(repo: String) async throws -> [GitFileChange] { [GitFileChange(path: "a.txt", kind: .modified)] }
    func diff(repo: String, change: GitFileChange) async throws -> String { text }
    func diff(repo: String, change: GitFileChange, side: GitDiffSide) async throws -> String { text }
    func worktrees(repo: String) async throws -> [GitWorktree] { [] }
    func branches(repo: String) async throws -> [GitBranch] { [] }
    func apply(repo: String, patch: String, action: GitPatchAction) async throws { lock.withLock { log.append("apply \(action.rawValue)\n\(patch)") } }
}

@MainActor
final class DiffInlineTests: XCTestCase {
    static let long = (0..<20).map { " c\($0)\n" }.joined()
    static let text = "diff --git a/a.txt b/a.txt\n--- a/a.txt\n+++ b/a.txt\n@@ -1,23 +1,23 @@\n-old word\n+new word\n\(long) tail\n-x\n+y\n"

    func model(_ git: FixedDiffGit) -> ChangesModel {
        ChangesModel(repo: "/w/r", git: git, defaults: UserDefaults(suiteName: "diff-\(UUID().uuidString)")!)
    }

    func testItemsCarryCommentRowIDsAndWordMarks() async {
        let m = model(FixedDiffGit(Self.text))
        await m.load()
        XCTAssertEqual(m.blockCount, 2)
        let rows = m.items.compactMap { item -> DiffViewRow? in if case .row(let r) = item { r } else { nil } }
        let added = rows.first { $0.line.tone == .added }
        XCTAssertEqual(added?.line.gutter2, "1")
        XCTAssertEqual(added?.line.wordMarks, [0..<3])
        XCTAssertEqual(added?.firstInBlock, false)
        XCTAssertTrue(rows.allSatisfy { m.rows.indices.contains($0.line.id) && m.rows[$0.line.id].text == $0.line.text })
        XCTAssertTrue(m.items.contains { if case .fold = $0 { true } else { false } })
    }

    func testExpandFoldRecomputes() async throws {
        let m = model(FixedDiffGit(Self.text))
        await m.load()
        let key = try XCTUnwrap(m.items.compactMap { item -> String? in if case .fold(_, let k, _) = item { k } else { nil } }.first)
        let before = m.items.count
        await m.expand(key)
        XCTAssertGreaterThan(m.items.count, before)
        XCTAssertFalse(m.items.contains { if case .fold = $0 { true } else { false } })
        await m.load()
        XCTAssertTrue(m.items.contains { if case .fold = $0 { true } else { false } })
    }

    func testStepBlockWraps() async {
        let m = model(FixedDiffGit(Self.text))
        await m.load()
        XCTAssertEqual(m.currentBlock, 0)
        m.stepBlock(1)
        XCTAssertEqual(m.currentBlock, 1)
        m.stepBlock(1)
        XCTAssertEqual(m.currentBlock, 0)
        m.stepBlock(-1)
        XCTAssertEqual(m.currentBlock, 1)
        m.focusBlock(9)
        XCTAssertEqual(m.currentBlock, 1)
    }

    func testRevertNeedsConfirmThenAppliesReverse() async throws {
        let git = FixedDiffGit(Self.text)
        let m = model(git)
        await m.load()
        XCTAssertTrue(m.canRevertBlocks)
        m.requestRevert(block: 1)
        XCTAssertEqual(git.writes, [])
        guard case .revertBlock(_, 1, let preview) = m.confirm else { return XCTFail("no confirm") }
        XCTAssertTrue(preview.contains("-x"))
        await m.confirmPending()
        XCTAssertEqual(git.writes.count, 1)
        XCTAssertTrue(git.writes[0].hasPrefix("apply discard"))
        XCTAssertTrue(git.writes[0].contains("+y"))
        XCTAssertFalse(git.writes[0].contains("+new word"))
    }

    func testRevertOutOfRangeIgnored() async {
        let git = FixedDiffGit(Self.text)
        let m = model(git)
        await m.load()
        m.confirm = nil
        XCTAssertTrue(m.canRevertBlocks)
        m.requestRevert(block: 7)
        XCTAssertNil(m.confirm)
    }

    func testHunkBarsGapForFirstHunk() async {
        let m = model(FixedDiffGit(Self.text))
        await m.load()
        guard case .gap(_, 0) = m.items.first else { return XCTFail("no gap") }
    }

    func testOptionsChangeRebuildsWithoutMarks() async {
        let m = model(FixedDiffGit(Self.text))
        await m.load()
        await m.setOptions(DiffOptions(highlight: .lines, collapse: false))
        let marks = m.items.compactMap { item -> [Range<Int>]? in if case .row(let r) = item { r.line.wordMarks } else { nil } }.flatMap { $0 }
        XCTAssertTrue(marks.isEmpty)
        XCTAssertFalse(m.items.contains { if case .fold = $0 { true } else { false } })
    }

    func testBigDiffItemsAndOrphanIDs() {
        var t = "--- a/big\n+++ b/big\n@@ -1,20000 +1,20000 @@\n"
        for i in 0..<20_000 { t += i % 7 == 0 ? "-old \(i)\n+new \(i)\n" : " ctx \(i)\n" }
        let parsed = ChangesModel.parse(t, language: nil, options: DiffOptions(collapse: false))
        let items = DiffItemsBuilder.build(parsed.inline, rows: parsed.lines, rowIDs: parsed.rowIDs, hunkBars: true)
        XCTAssertGreaterThan(items.count, 20_000)
        XCTAssertEqual(Set(items.map(\.id)).count, items.count)
    }
}
