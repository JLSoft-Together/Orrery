import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureGit

@MainActor
final class SplitDiffTests: XCTestCase {
    func model(_ text: String) -> (ChangesModel, FixedDiffGit) {
        let git = FixedDiffGit(text)
        return (ChangesModel(repo: "/w/r", git: git, defaults: UserDefaults(suiteName: "split-\(UUID().uuidString)")!), git)
    }

    func testSwitchingLayoutBuildsSplitAndKeepsBlock() async {
        let (m, _) = model(DiffInlineTests.text)
        await m.load()
        XCTAssertEqual(m.layout, .inline)
        XCTAssertTrue(m.split.left.isEmpty)
        m.focusBlock(1)
        await m.setLayout(.split)
        XCTAssertEqual(m.layout, .split)
        XCTAssertEqual(m.split.blocks.count, 2)
        XCTAssertEqual(m.split.left.count, m.split.right.count)
        XCTAssertEqual(m.currentBlock, 1)
        XCTAssertEqual(m.blockCount, 2)
        await m.setLayout(.inline)
        XCTAssertFalse(m.items.isEmpty)
    }

    func testSplitReloadsOnSelectAndExpand() async throws {
        let (m, _) = model(DiffInlineTests.text)
        await m.setLayout(.split)
        await m.load()
        XCTAssertFalse(m.split.left.isEmpty)
        let fold = try XCTUnwrap(m.split.left.first { $0.kind == .fold })
        await m.expand(fold.key)
        XCTAssertFalse(m.split.left.contains { $0.kind == .fold })
    }

    func testPopupInfoCarriesOldLinesAndSteps() async {
        let (m, _) = model(DiffInlineTests.text)
        await m.load()
        await m.setLayout(.split)
        let info = m.popupInfo(0)
        XCTAssertEqual(info?.kind, .modified)
        XCTAssertEqual(info?.old.map(\.text), ["old word"])
        XCTAssertEqual(info?.total, 2)
        XCTAssertNil(m.popupInfo(9))
        XCTAssertEqual(HunkPopupText.step(1, delta: 1, total: 2), 0)
        XCTAssertEqual(HunkPopupText.step(0, delta: -1, total: 2), 1)
        XCTAssertEqual(HunkPopupText.copy(info!), "old word")
        XCTAssertEqual(HunkPopupText.kindKey(.added), "diff.kind.added")
    }

    func testRollbackFromSplitUsesSameConfirmFlow() async {
        let (m, git) = model(DiffInlineTests.text)
        await m.load()
        await m.setLayout(.split)
        m.requestRevert(block: 0)
        guard case .revertBlock(_, 0, _) = m.confirm else { return XCTFail("no confirm") }
        await m.confirmPending()
        XCTAssertEqual(git.writes.count, 1)
        XCTAssertTrue(git.writes[0].contains("-old word"))
        XCTAssertFalse(git.writes[0].contains("-x"))
    }

    func testAlignOptionPadsRows() async {
        let (m, _) = model("--- a/a\n+++ b/a\n@@ -1,3 +1,5 @@\n a\n-b\n+b1\n+b2\n+b3\n c\n")
        await m.load()
        await m.setLayout(.split)
        XCTAssertNotEqual(m.split.left.count, m.split.right.count)
        await m.setOptions(DiffOptions(collapse: false, align: true))
        XCTAssertEqual(m.split.left.count, m.split.right.count)
        XCTAssertTrue(m.split.left.contains { $0.kind == .pad })
    }
}
