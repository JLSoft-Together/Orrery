import XCTest
import AppKit
import OrreryBridge
import OrreryUI
@testable import FeatureGit

@MainActor
final class ChangesStashSplitTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "stash-\(UUID().uuidString)")! }

    func testStashNameUsesBranchAndMinutes() {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = TimeZone(identifier: "UTC")!
        let date = Date(timeIntervalSince1970: 1_797_498_300)
        XCTAssertEqual(StashName.make(branch: "main", now: date, calendar: cal), "main 2026-12-17 09:05")
        XCTAssertEqual(StashName.make(branch: nil, now: date, calendar: cal), "HEAD 2026-12-17 09:05")
        XCTAssertEqual(StashName.clean("  a\nb "), "a b")
        XCTAssertEqual(StashName.clean(String(repeating: "q", count: 260)).count, StashName.maxLength)
    }

    func testStashTrackedKeepsUntracked() async {
        let m = ChangesModel(repo: "/w/orrery", git: SampleGitSource(), defaults: defaults())
        await m.load()
        XCTAssertTrue(m.canStash)
        m.requestStash()
        XCTAssertEqual(m.stashAsk?.hasUntracked, true)
        XCTAssertEqual(m.stashAsk?.branch, "feat/native-ui")
        m.stashAsk?.name = "wip"
        await m.submitStash()
        XCTAssertNil(m.stashAsk)
        XCTAssertEqual(m.files.map(\.path), ["src/rail/tree_cache.rs"])
        XCTAssertEqual(m.note?.error, false)
    }

    func testStashWithUntrackedEmptiesTree() async {
        let m = ChangesModel(repo: "/w/orrery", git: SampleGitSource(), defaults: defaults())
        await m.load()
        m.requestStash()
        m.stashAsk?.untracked = true
        await m.submitStash()
        XCTAssertTrue(m.files.isEmpty)
        XCTAssertFalse(m.canStash)
        m.requestStash()
        XCTAssertNil(m.stashAsk)
    }

    func testCancelStashDoesNotWrite() async {
        let m = ChangesModel(repo: "/w/orrery", git: SampleGitSource(), defaults: defaults())
        await m.load()
        m.requestStash()
        m.cancelStash()
        XCTAssertNil(m.stashAsk)
        XCTAssertEqual(m.files.count, 4)
    }

    func testUnavailableStashShowsError() async {
        let m = ChangesModel(repo: "/w/r", git: FixedDiffGit(DiffInlineTests.text), defaults: defaults())
        await m.load()
        m.requestStash()
        await m.submitStash()
        XCTAssertEqual(m.note?.error, true)
    }

    func splitModel() async -> ChangesModel {
        let m = ChangesModel(repo: "/w/r", git: FixedDiffGit(DiffInlineTests.text), defaults: defaults())
        await m.load()
        await m.setLayout(.split)
        return m
    }

    func testSplitSelectionMapsToCommentRows() async throws {
        let m = await splitModel()
        let added = try XCTUnwrap(m.split.right.first { $0.kind == .added })
        let removed = try XCTUnwrap(m.split.left.first { $0.kind == .removed })
        let rid = try XCTUnwrap(m.commentMap.id(for: added, pane: .right))
        XCTAssertEqual(m.rows[rid].text, added.text)
        XCTAssertEqual(m.rows[rid].tone, .added)
        let lid = try XCTUnwrap(m.commentMap.id(for: removed, pane: .left))
        XCTAssertEqual(m.rows[lid].tone, .removed)
        m.selectSplit(added, .right, extend: false)
        XCTAssertEqual(m.comments.selection, rid...rid)
        XCTAssertTrue(m.splitSelected(added, .right))
        XCTAssertFalse(m.splitSelected(removed, .left))
        m.selectSplit(removed, .left, extend: true)
        XCTAssertTrue(m.splitSelected(removed, .left))
        XCTAssertTrue(m.splitSelected(added, .right))
        m.selectSplit(added, .right, extend: false)
        XCTAssertEqual(m.comments.selection, rid...rid)
        m.selectSplit(added, .right, extend: false)
        XCTAssertNil(m.comments.selection)
    }

    func testSplitCommentCanBeSavedAndAnchored() async throws {
        let m = await splitModel()
        let added = try XCTUnwrap(m.split.right.first { $0.kind == .added })
        m.selectSplit(added, .right, extend: false)
        m.comments.draft = "check"
        XCTAssertTrue(m.comments.save(path: "a.txt", rows: m.rows))
        XCTAssertEqual(m.comments.comments(for: "a.txt").first?.endLine, added.new)
        XCTAssertNil(m.comments.selection)
    }

    func testPadAndFoldRowsAreNotSelectable() async throws {
        let m = await splitModel()
        let fold = try XCTUnwrap(m.split.left.first { $0.kind == .fold })
        XCTAssertNil(m.commentMap.id(for: fold, pane: .left))
        m.selectSplit(fold, .left, extend: false)
        XCTAssertNil(m.comments.selection)
    }

    func testOptionChoicesRejectUnknownContext() {
        let base = DiffOptions()
        XCTAssertEqual(DiffOptionChoices.applying({ $0.context = 5 }, to: base).context, 5)
        XCTAssertEqual(DiffOptionChoices.applying({ $0.context = 4 }, to: base).context, 3)
        XCTAssertTrue(DiffOptionChoices.applying({ $0.align = true }, to: base).align)
    }

    func testChangeOptionsRecomputesAndCollapsesOff() async {
        let m = await splitModel()
        XCTAssertTrue(m.split.left.contains { $0.kind == .fold })
        await m.setOptions(DiffOptionChoices.applying({ $0.collapse = false }, to: m.diffOptions))
        XCTAssertFalse(m.split.left.contains { $0.kind == .fold })
        await m.setOptions(DiffOptionChoices.applying({ $0.align = true }, to: m.diffOptions))
        XCTAssertTrue(m.diffOptions.align)
        XCTAssertEqual(m.split.left.count, m.split.right.count)
    }

    func testStepBlockWrapsAndMovesOpenPopup() async {
        let m = await splitModel()
        XCTAssertEqual(m.blockCount, 2)
        m.stepBlock(-1)
        XCTAssertEqual(m.currentBlock, 1)
        m.popupBlock = 1
        m.stepBlock(1)
        XCTAssertEqual(m.currentBlock, 0)
        XCTAssertEqual(m.popupBlock, 0)
    }

    func testF7KeyEquivalentIsAppKitFunctionKey() {
        XCTAssertEqual(DiffStepKey.f7.character.unicodeScalars.first?.value, 0xF70A)
        XCTAssertEqual(Int(NSF7FunctionKey), 0xF70A)
    }
}
