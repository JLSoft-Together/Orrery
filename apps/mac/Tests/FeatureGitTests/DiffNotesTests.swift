import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureGit

@MainActor
final class DiffNotesTests: XCTestCase {
    private func defaults() -> UserDefaults {
        let d = UserDefaults(suiteName: "diffnotes.\(UUID().uuidString)")!
        return d
    }

    func testPromptUsesCoreFormatWithRemovedLabelAndRange() {
        let items = [
            DiffComment(path: "src/a.rs", startLine: 3, endLine: 5, snippet: ["let x = 1;"], text: "rename"),
            DiffComment(path: "src/a.rs", startLine: 9, endLine: 9, snippet: ["old()"], text: "why removed", removed: true)
        ]
        let built = DiffNotesPrompt.build(items, repo: "/w/orrery")
        XCTAssertEqual(built.included, 2)
        XCTAssertTrue(built.text.contains("orrery"))
        XCTAssertTrue(built.text.contains("src/a.rs:3"))
        XCTAssertTrue(built.text.contains("(lines 3-5) rename"))
        XCTAssertTrue(built.text.contains("src/a.rs:9 (removed line)"))
    }

    func testPromptMasksSecretsAndCapsLength() {
        let secret = "token sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789"
        let one = DiffNotesPrompt.build([DiffComment(path: "a", startLine: 1, endLine: 1, snippet: [], text: secret)], repo: "/r")
        XCTAssertFalse(one.text.contains("abcdefghijklmnopqrstuvwxyz0123456789"))
        let long = String(repeating: "lorem ipsum ", count: 35)
        let many = (0..<40).map { DiffComment(path: "f\($0).swift", startLine: $0 + 1, endLine: $0 + 1, snippet: [long], text: long) }
        let built = DiffNotesPrompt.build(many, repo: "/r")
        XCTAssertLessThanOrEqual(built.text.utf16.count, DiffNotesCore.maxChars)
        XCTAssertLessThan(built.included, 40)
        XCTAssertGreaterThan(built.included, 0)
    }

    func testEmptyGivesNothing() {
        let built = DiffNotesPrompt.build([], repo: "/r")
        XCTAssertEqual(built.text, "")
        XCTAssertEqual(built.included, 0)
    }

    func testLegacyStoredCommentDecodesWithoutRemoved() throws {
        let json = #"[{"id":"1","path":"a","startLine":2,"endLine":2,"snippet":["x"],"text":"t","stale":false}]"#
        let list = try JSONDecoder().decode([DiffComment].self, from: Data(json.utf8))
        XCTAssertNil(list.first?.removed)
    }

    func testRemovedLineNoteIsFlaggedAndPersisted() {
        let d = defaults()
        let m = CommentsModel(repo: "/w/r", defaults: d)
        let rows = [
            CodeLine(id: 1, gutter: "7", gutter2: nil, text: "gone", tone: .removed),
            CodeLine(id: 2, gutter: "8", gutter2: "7", text: "kept", tone: .added)
        ]
        m.select(1, extend: false)
        m.draft = "why"
        XCTAssertTrue(m.save(path: "a.swift", rows: rows))
        XCTAssertEqual(m.items.first?.removed, true)
        m.select(2, extend: false)
        m.draft = "ok"
        XCTAssertTrue(m.save(path: "a.swift", rows: rows))
        XCTAssertNil(m.items.last?.removed)
        XCTAssertEqual(CommentsModel(repo: "/w/r", defaults: d).items.first?.removed, true)
    }

    func testSendFillsComposerAndNeverSubmits() async {
        let m = CommentsModel(repo: "/w/r", defaults: defaults())
        let rows = [CodeLine(id: 1, gutter: "1", gutter2: "1", text: "let a", tone: .added)]
        m.select(1, extend: false)
        m.draft = "check"
        XCTAssertTrue(m.save(path: "a.swift", rows: rows))
        let input = RecordingPaneInput(result: .pasted)
        await m.send(to: CommentTarget(id: "tab:t", title: "Claude", target: .tab("t")), input: input)
        let sent = await input.sent
        XCTAssertEqual(sent.count, 1)
        let text = sent.first?.1 ?? ""
        XCTAssertTrue(text.contains("a.swift:1"))
        XCTAssertTrue(text.contains("check"))
        XCTAssertFalse(text.contains("\r"))
        XCTAssertEqual(m.note?.error, false)
    }

    func testSendRefusedShowsErrorNote() async {
        let m = CommentsModel(repo: "/w/r", defaults: defaults())
        let rows = [CodeLine(id: 1, gutter: "1", gutter2: "1", text: "let a", tone: .added)]
        m.select(1, extend: false)
        m.draft = "check"
        _ = m.save(path: "a.swift", rows: rows)
        await m.send(to: CommentTarget(id: "tab:t", title: "Claude", target: .tab("t")), input: RecordingPaneInput(result: .unavailable))
        XCTAssertEqual(m.note?.error, true)
    }

    func testNoteWithoutLineFallsBackToLineOne() {
        let built = DiffNotesPrompt.build([DiffComment(path: "src/b.rs", startLine: nil, endLine: nil, snippet: [], text: "check this")], repo: "/r")
        XCTAssertEqual(built.included, 1)
        XCTAssertTrue(built.text.contains("src/b.rs"))
        XCTAssertTrue(built.text.contains("check this"))
    }

    func testBlankNotesAreNotCounted() {
        let items = [
            DiffComment(path: "a", startLine: 1, endLine: 1, snippet: [], text: "  \n "),
            DiffComment(path: "b", startLine: 2, endLine: 2, snippet: [], text: "real")
        ]
        let built = DiffNotesPrompt.build(items, repo: "/r")
        XCTAssertEqual(built.included, 1)
    }

    func testSendWithOnlyBlankNotesDoesNotInsert() async {
        let d = defaults()
        let blank = [DiffComment(path: "a", startLine: 1, endLine: 1, snippet: [], text: "   ")]
        d.set(try? JSONEncoder().encode(blank), forKey: Prefs.diffComments("/w/r"))
        let m = CommentsModel(repo: "/w/r", defaults: d)
        XCTAssertEqual(m.items.count, 1)
        let input = RecordingPaneInput(result: .pasted)
        await m.send(to: CommentTarget(id: "tab:t", title: "Claude", target: .tab("t")), input: input)
        let sent = await input.sent
        XCTAssertTrue(sent.isEmpty)
        XCTAssertEqual(m.note?.error, true)
    }
}
