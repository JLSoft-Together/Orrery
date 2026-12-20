import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureGit

@MainActor
final class FixB3Tests: XCTestCase {
    func testFileLevelCommentHasNoFakeLine() {
        let items = [
            DiffComment(path: "src/a.rs", startLine: nil, endLine: nil, snippet: [], text: "split this file"),
            DiffComment(path: "src/a.rs", startLine: 4, endLine: 4, snippet: ["x"], text: "rename")
        ]
        let input = DiffNotesPrompt.inputs(items)
        XCTAssertEqual(input[0].line, DiffNotesPrompt.fileLevel)
        XCTAssertEqual(input[1].line, 4)
        let built = DiffNotesPrompt.build(items, repo: "/w/r")
        XCTAssertEqual(built.included, 2)
        XCTAssertFalse(built.text.contains("src/a.rs:0"))
        XCTAssertFalse(built.text.contains("src/a.rs:1 "))
        XCTAssertTrue(built.text.contains("src/a.rs (whole file)") || built.text.contains("src/a.rs (cả file)"))
        XCTAssertTrue(built.text.contains("src/a.rs:4"))
    }

    func testMarkFileLevelKeepsRemovedLabel() {
        let text = "1. a.swift:0 (removed line)\n   t\n2. b.swift:7\n   u"
        let out = DiffNotesPrompt.markFileLevel(text, label: "(file)")
        XCTAssertTrue(out.contains("1. a.swift (file) (removed line)"))
        XCTAssertTrue(out.contains("2. b.swift:7"))
    }

    func testStagedStateAlwaysHasBadge() {
        XCTAssertEqual(ChangesRowStyle.stageBadge(.staged)?.key, "git.stage.staged")
        XCTAssertEqual(ChangesRowStyle.stageBadge(.partial)?.key, "git.stage.partial")
        XCTAssertNil(ChangesRowStyle.stageBadge(.unstaged))
        XCTAssertEqual(ChangesRowStyle.stageActionKey(.staged), "git.unstage.file")
        XCTAssertEqual(ChangesRowStyle.stageActionKey(.partial), "git.stage.file")
        XCTAssertEqual(ChangesRowStyle.stageActionKey(.unstaged), "git.stage.file")
    }
}
