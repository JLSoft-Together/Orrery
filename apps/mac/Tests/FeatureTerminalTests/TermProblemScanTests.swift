import XCTest
import OrreryBridge
@testable import FeatureTerminal

@MainActor
private final class FakePane: TermScanPane {
    var scanCwd: String?
    var scanSignals = TermScanSignals()
    var scanCursorRow: Int? = 0
    var lines: [String] = []
    var reads = 0

    init(cwd: String) { scanCwd = cwd }

    func scanLines(_ cursor: inout TermScanCursor) -> [String] {
        reads += 1
        return lines
    }
}

@MainActor
final class TermProblemScanTests: XCTestCase {
    private var published: [[TerminalProblem]] = []

    private func scanner(roots: [String] = ["/w"]) -> TermProblemScanner {
        let s = TermProblemScanner()
        s.roots = { roots }
        s.publish = { [weak self] in self?.published.append($0) }
        s.parse = { lines, cwd in lines.map { TerminalProblem(file: "\(cwd)/\($0)", line: 1, col: 1, message: $0, severity: "error") } }
        return s
    }

    func testRowsAreReadOnceAndWrappedRowsJoin() {
        var c = TermScanCursor()
        XCTAssertEqual(c.range(liveTop: 3, rows: 4), 0..<7)
        let rows = [TermScanRow(abs: 0, wrapped: false, text: "one  "), TermScanRow(abs: 1, wrapped: false, text: "lo"), TermScanRow(abs: 2, wrapped: true, text: "ng"), TermScanRow(abs: 6, wrapped: false, text: "pro")]
        XCTAssertEqual(c.lines(rows, liveTop: 3, cursorRow: 6, cursorColumn: 3), ["one", "long"])
        XCTAssertEqual(c.range(liveTop: 3, rows: 4), 3..<7)
        c.expire(6)
        XCTAssertEqual(c.range(liveTop: 3, rows: 4), 6..<7)
        XCTAssertEqual(c.range(liveTop: 9000, rows: 4).count <= TermScanCursor.maxLines, true)
    }

    func testOnlyPanesUnderAWantedRootAreRead() async {
        let s = scanner(roots: [])
        let pane = FakePane(cwd: "/w/app")
        pane.lines = ["a.ts"]
        s.output("t1", view: pane)
        await s.finish()
        XCTAssertEqual(pane.reads, 0)
        s.roots = { ["/w"] }
        s.rootsChanged()
        await s.finish()
        XCTAssertEqual(published.last?.map(\.file), ["/w/app/a.ts"])
    }

    func testNewCommandEnterAndCloseDropOldProblems() async {
        let s = scanner()
        let pane = FakePane(cwd: "/w")
        pane.lines = ["a.ts"]
        s.output("t1", view: pane)
        await s.finish()
        XCTAssertEqual(published.last?.count, 1)
        pane.lines = []
        pane.scanSignals.running = 4
        s.output("t1", view: pane)
        await s.finish()
        XCTAssertEqual(published.last, [])
        pane.lines = ["b.ts"]
        s.output("t1", view: pane)
        await s.finish()
        pane.lines = []
        pane.scanSignals.submits = 1
        s.output("t1", view: pane)
        await s.finish()
        XCTAssertEqual(published.last, [])
        pane.lines = ["c.ts"]
        s.output("t1", view: pane)
        await s.finish()
        s.close("t1")
        XCTAssertEqual(published.last, [])
    }

    func testDismissDropsTheProblemsOfThatFolder() async {
        let s = scanner()
        let pane = FakePane(cwd: "/w")
        pane.lines = ["a.ts"]
        s.output("t1", view: pane)
        await s.finish()
        s.dismiss(under: "/elsewhere")
        XCTAssertEqual(published.count, 1)
        s.dismiss(under: "/w")
        XCTAssertEqual(published.last, [])
    }

    func testALateScanAfterClearIsNotShown() async {
        let s = scanner()
        let gate = DispatchSemaphore(value: 0)
        s.parse = { lines, cwd in
            gate.wait()
            return lines.map { TerminalProblem(file: "\(cwd)/\($0)", line: 1, col: 1, message: $0, severity: "error") }
        }
        let pane = FakePane(cwd: "/w")
        pane.lines = ["old.ts"]
        s.output("t1", view: pane)
        for _ in 0..<500 where pane.reads == 0 { try? await Task.sleep(for: .milliseconds(2)) }
        pane.lines = []
        s.dismiss(under: "/w")
        gate.signal()
        await s.finish()
        XCTAssertTrue(published.isEmpty)
    }
}

@MainActor
final class TermScanViewTests: XCTestCase {
    func testScreenTextIsReadWithoutTheUnfinishedLineOrAlternateScreen() {
        let v = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        v.feed(text: "src/a.ts(1,1): error TS1: x\r\ntyping")
        var cursor = TermScanCursor()
        XCTAssertEqual(v.scanLines(&cursor).filter { !$0.isEmpty }, ["src/a.ts(1,1): error TS1: x"])
        v.feed(text: "\u{1b}[?1049hfull screen\r\n")
        XCTAssertTrue(v.scanLines(&cursor).isEmpty)
        v.close()
    }
}
