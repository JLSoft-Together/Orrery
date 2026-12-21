import XCTest
import AppKit
import SwiftTerm
import OrreryBridge
@testable import FeatureTerminal

@MainActor
final class CmdHistTests: XCTestCase {
    private func reply(_ rows: [(String, Int, Double)]) -> JSONValue {
        .array(rows.map { .object(["cmd": .string($0.0), "code": .number(Double($0.1)), "ms": .number(5), "at": .number($0.2)]) })
    }

    func testParseMasksAndSkipsBlank() {
        let v = reply([("echo a", 0, 3), ("   ", 0, 2), ("curl -H token=abc", 1, 1)])
        let rows = CmdHistRules.parse(v, mask: { $0.replacingOccurrences(of: "abc", with: "****") })
        XCTAssertEqual(rows.map(\.cmd), ["echo a", "curl -H token=****"])
        XCTAssertTrue(rows[1].failed)
        XCTAssertFalse(rows[0].failed)
    }

    func testParseRejectsNonArrayAndCaps() {
        XCTAssertTrue(CmdHistRules.parse(.null, mask: { $0 }).isEmpty)
        let many = reply((0..<300).map { ("c\($0)", 0, Double($0)) })
        XCTAssertEqual(CmdHistRules.parse(many, mask: { $0 }).count, CmdHistRules.maxRows)
    }

    func testFilterIsCaseInsensitiveAllTokens() {
        let items = CmdHistRules.parse(reply([("git Status", 0, 3), ("git log", 0, 2), ("npm test", 0, 1)]), mask: { $0 })
        XCTAssertEqual(CmdHistRules.filter(items, query: "GIT st").map(\.cmd), ["git Status"])
        XCTAssertEqual(CmdHistRules.filter(items, query: "  ").count, 3)
        XCTAssertTrue(CmdHistRules.filter(items, query: "zzz").isEmpty)
    }

    func testProjectRequiresAbsolutePath() {
        XCTAssertNil(CmdHistRules.project(nil))
        XCTAssertNil(CmdHistRules.project("rel/dir"))
        XCTAssertEqual(CmdHistRules.project("/work/app"), "/work/app")
    }

    func testMultilineInsertsFirstLineUnlessBracketed() {
        XCTAssertEqual(CmdHistRules.insertion("a\nb", bracketed: true).text, "a\nb")
        XCTAssertFalse(CmdHistRules.insertion("a\nb", bracketed: true).firstLineOnly)
        let plain = CmdHistRules.insertion("a\nb", bracketed: false)
        XCTAssertEqual(plain.text, "a")
        XCTAssertTrue(plain.firstLineOnly)
        XCTAssertEqual(CmdHistRules.insertion("ls -la", bracketed: false).text, "ls -la")
    }

    func testBracketedModeReadsSwiftTermState() {
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 400, height: 200))
        XCTAssertFalse(TerminalRegistry.bracketedMode(of: view))
        view.feed(byteArray: Array("\u{1b}[?2004h".utf8)[...])
        XCTAssertTrue(TerminalRegistry.bracketedMode(of: view))
        view.feed(byteArray: Array("\u{1b}[?2004l".utf8)[...])
        XCTAssertFalse(TerminalRegistry.bracketedMode(of: view))
    }

    func testInsertionOffNeverContainsLineBreaks() {
        for cmd in ["a\nb", "a\r\nb", "a\rb", "\u{1b}[201~a\nb"] {
            let plan = CmdHistRules.insertion(cmd, bracketed: false)
            XCTAssertFalse(plan.text.contains("\n"))
            XCTAssertFalse(plan.text.contains("\r"))
            XCTAssertTrue(plan.firstLineOnly)
        }
        XCTAssertEqual(CmdHistRules.insertion("a\r\nb\nc", bracketed: true).text, "a\nb\nc")
    }

    func testInsertionStripsControlCharacters() {
        XCTAssertEqual(CmdHistRules.insertion("ls\u{1b}[31m\u{7}\u{7f} -a\t-l", bracketed: false).text, "ls[31m -a\t-l")
        XCTAssertEqual(CmdHistRules.insertion("a\u{3}\nb\u{0}", bracketed: true).text, "a\nb")
    }

    func testOneLineJoinsMultiline() {
        XCTAssertEqual(CmdHistRules.oneLine("a \\\n  b\n\nc"), "a \\ b c")
    }

    func testModelLoadsAndNavigates() async {
        let model = CmdHistModel(cwd: "/work/app", fetch: { project in
            XCTAssertEqual(project, "/work/app")
            return .success(.array([
                .object(["cmd": .string("b"), "code": .number(0), "at": .number(2)]),
                .object(["cmd": .string("a"), "code": .number(1), "at": .number(1)]),
            ]))
        })
        XCTAssertEqual(model.phase, .idle)
        await model.load()
        XCTAssertEqual(model.phase, .ready)
        XCTAssertEqual(model.current?.cmd, "b")
        model.move(1)
        XCTAssertEqual(model.current?.cmd, "a")
        model.move(1)
        XCTAssertEqual(model.current?.cmd, "b")
        model.move(-1)
        XCTAssertEqual(model.current?.cmd, "a")
        model.query = "b"
        XCTAssertEqual(model.selected, 0)
        XCTAssertEqual(model.rows.map(\.cmd), ["b"])
    }

    func testModelNoProjectAndFailure() async {
        let none = CmdHistModel(cwd: nil, fetch: { _ in XCTFail(); return .success(.null) })
        await none.load()
        XCTAssertEqual(none.phase, .noProject)
        let bad = CmdHistModel(cwd: "/x", fetch: { _ in .failure(.offline) })
        await bad.load()
        guard case .failed = bad.phase else { return XCTFail("\(bad.phase)") }
        XCTAssertTrue(bad.items.isEmpty)
    }

    func testEmptyReplyIsReadyWithNoRows() async {
        let model = CmdHistModel(cwd: "/x", fetch: { _ in .success(.array([])) })
        await model.load()
        XCTAssertEqual(model.phase, .ready)
        XCTAssertTrue(model.items.isEmpty)
        XCTAssertNil(model.current)
    }
}
