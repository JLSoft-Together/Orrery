import XCTest
@testable import EditorKit

final class LexerEngineTests: XCTestCase {
    private func lex(_ s: String, _ st: LexState = .normal) -> ([Span], LexState) {
        var spans: [Span] = []
        let u = Array(s.utf16)
        let end = u.withUnsafeBufferPointer { TSLexer.lex($0, start: st, spans: &spans) }
        return (spans, end)
    }

    func testKeywordStringCommentNumber() {
        let (spans, end) = lex("const x = 'a' + 42 // note")
        XCTAssertEqual(end, .normal)
        XCTAssertEqual(spans.map(\.kind), [.keyword, .string, .number, .comment])
    }

    func testBlockCommentAcrossLines() {
        let (_, e1) = lex("/* open")
        XCTAssertEqual(e1, .blockComment)
        let (s2, e2) = lex("still */ let y", .blockComment)
        XCTAssertEqual(e2, .normal)
        XCTAssertEqual(s2.first?.kind, .comment)
        XCTAssertEqual(s2.last?.kind, .keyword)
    }

    func testTemplateAcrossLines() {
        let (_, e1) = lex("const t = `abc")
        XCTAssertEqual(e1, .template)
        let (_, e2) = lex("def` + 1", .template)
        XCTAssertEqual(e2, .normal)
    }

    func testLineIndexAndEdit() {
        let e = EditorEngine(text: "a\nbb\nccc\n")
        XCTAssertEqual(e.lineCount, 4)
        XCTAssertEqual(e.line(forOffset: 0), 0)
        XCTAssertEqual(e.line(forOffset: 2), 1)
        XCTAssertEqual(e.line(forOffset: 5), 2)
        let eff = e.applyEdit(range: NSRange(location: 3, length: 0), replacement: Array("x\ny\n".utf16))
        XCTAssertEqual(eff.firstLine, 1)
        XCTAssertEqual(eff.insertedLines, 3)
        XCTAssertEqual(e.snapshotString(), "a\nbx\ny\nb\nccc\n")
        XCTAssertEqual(e.lineCount, 6)
        XCTAssertEqual(e.line(forOffset: 8), 3)
    }

    func testEditChangesBlockCommentStateDownstream() {
        let e = EditorEngine(text: "let a\nlet b\nlet c\n")
        e.fullStatePass()
        let eff = e.applyEdit(range: NSRange(location: 0, length: 0), replacement: Array("/* ".utf16))
        XCTAssertTrue(eff.stateChanged)
        let sp = e.spans(lines: 2..<3)
        XCTAssertEqual(sp.first?.spans.first?.kind, .comment)
        let eff2 = e.applyEdit(range: NSRange(location: 0, length: 3), replacement: [])
        XCTAssertTrue(eff2.stateChanged)
        let sp2 = e.spans(lines: 2..<3)
        XCTAssertEqual(sp2.first?.spans.first?.kind, .keyword)
    }

    func testRandomEditsKeepEngineInSyncWithString() {
        var ref = SampleCode.generate(lines: 200)
        let e = EditorEngine(text: ref)
        for _ in 0..<500 {
            let len = ref.utf16.count
            let loc = Int.random(in: 0...len)
            let rl = Int.random(in: 0...min(20, len - loc))
            let ins = ["x", "\n", "/*", "*/", "`", "ab\ncd", ""].randomElement()!
            _ = e.applyEdit(range: NSRange(location: loc, length: rl), replacement: Array(ins.utf16))
            let ns = NSMutableString(string: ref)
            ns.replaceCharacters(in: NSRange(location: loc, length: rl), with: ins)
            ref = ns as String
        }
        XCTAssertEqual(e.snapshotString(), ref)
        let fresh = EditorEngine(text: ref)
        let a = e.spans(lines: 0..<e.lineCount)
        let b = fresh.spans(lines: 0..<fresh.lineCount)
        XCTAssertEqual(a.count, b.count)
        for (x, y) in zip(a, b) {
            XCTAssertEqual(x.spans, y.spans)
            XCTAssertEqual(x.start, y.start)
        }
    }

    func testMarkersShiftOnEdit() {
        var m = LineMarkers()
        m.toggleBookmark(5)
        m.setDiff(7, .added)
        m.applyEdit(firstLine: 2, removedLines: 1, insertedLines: 3)
        XCTAssertTrue(m.bookmarks.contains(7))
        XCTAssertEqual(m.diff[9], .added)
        m.applyEdit(firstLine: 3, removedLines: 10, insertedLines: 1)
        XCTAssertTrue(m.bookmarks.isEmpty)
    }
}
