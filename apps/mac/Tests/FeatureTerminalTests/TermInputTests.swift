import XCTest
import AppKit
import SwiftTerm
import Synchronization
import OrreryUI
@testable import OrreryBridge
@testable import FeatureTerminal

final class RecPane: HubPane {
    let inputs = Mutex<[[UInt8]]>([])
    let paused = Mutex<[Bool]>([])
    let toggled = Mutex<[Int]>([])
    func input(_ bytes: [UInt8]) -> Bool {
        inputs.withLock { $0.append(bytes) }
        return true
    }
    func resize(cols: Int, rows: Int) {}
    func detach() {}
    func kill() {}
    func bookmarks() -> [HubBookmark] { [] }
    func toggleBookmark(line: Int) -> HubBookmarkToggle? {
        toggled.withLock { $0.append(line) }
        return nil
    }
    func setReadPaused(_ value: Bool) { paused.withLock { $0.append(value) } }
    var flat: [UInt8] { inputs.withLock { $0.flatMap { $0 } } }
}

final class RecHub: TerminalHub {
    let pane = RecPane()
    let cont = Mutex<AsyncStream<HubEvent>.Continuation?>(nil)
    func open(_ what: HubOpen, cols: Int, rows: Int) async -> HubSession? {
        let (events, c) = AsyncStream.makeStream(of: HubEvent.self)
        cont.withLock { $0 = c }
        return HubSession(pane: pane, events: events)
    }
    func ownerOf(_ pid: Int) async -> String? { nil }
    func sendKeys(owner: String, bytes: [UInt8]) async -> Bool { true }
    func menuChoices(owner: String) async -> HubMenu? { nil }
    func answerMenu(owner: String, item: Int) async -> Bool { true }
    func emit(_ e: HubEvent) { cont.withLock { _ = $0?.yield(e) } }
}

final class TermKeysTests: XCTestCase {
    private func key(_ code: UInt16, _ mods: NSEvent.ModifierFlags = []) -> TermKeyInput { TermKeyInput(keyCode: code, mods: mods) }

    func testShiftOrCtrlEnterInAgentPaneSendsLF() {
        var c = TermKeyContext()
        c.isShell = false
        XCTAssertEqual(TermKeys.decide(key(36, .shift), c), .send([0x0a]))
        XCTAssertEqual(TermKeys.decide(key(36, .control), c), .send([0x0a]))
        XCTAssertEqual(TermKeys.decide(key(76, .shift), c), .send([0x0a]))
        XCTAssertEqual(TermKeys.decide(key(36, .option), c), .send([0x0a]))
        XCTAssertEqual(TermKeys.decide(key(36, [.shift, .control]), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(36, [.shift, .option]), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(36), c), .pass)
        c.isShell = true
        XCTAssertEqual(TermKeys.decide(key(36, .shift), c), .pass)
    }

    func testParkedPaneOnlyWakesOnPlainEnter() {
        var c = TermKeyContext()
        c.parked = true
        XCTAssertEqual(TermKeys.decide(key(36), c), .wake)
        XCTAssertEqual(TermKeys.decide(key(36, .shift), c), .swallow)
        XCTAssertEqual(TermKeys.decide(key(0), c), .swallow)
        XCTAssertEqual(TermKeys.decide(key(8, .command), c), .pass)
    }

    func testBookmarkAndHistoryChords() {
        var c = TermKeyContext()
        c.canHistory = true
        XCTAssertEqual(TermKeys.decide(key(46, [.control, .option]), c), .bookmarkToggle)
        XCTAssertEqual(TermKeys.decide(key(126, [.control, .option]), c), .bookmarkJump(-1))
        XCTAssertEqual(TermKeys.decide(key(125, [.control, .option]), c), .bookmarkJump(1))
        XCTAssertEqual(TermKeys.decide(key(15, .control), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(15, [.control, .shift]), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(15, [.control, .option]), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(4, [.command, .shift]), c), .history)
        XCTAssertEqual(TermKeys.decide(key(4, .command), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(4, .shift), c), .pass)
        c.canHistory = false
        XCTAssertEqual(TermKeys.decide(key(4, [.command, .shift]), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(15, .control), c), .pass)
        c.isShell = false
        XCTAssertEqual(TermKeys.decide(key(46, [.control, .option]), c), .pass)
    }

    func testCommandChords() {
        var c = TermKeyContext()
        XCTAssertEqual(TermKeys.decide(key(3, .command), c), .find)
        XCTAssertEqual(TermKeys.decide(key(3, [.command, .shift]), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(3, .control), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(8, .command), c), .pass)
        c.hasSelection = true
        XCTAssertEqual(TermKeys.decide(key(8, .command), c), .copy)
        XCTAssertEqual(TermKeys.decide(key(8, .control), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(126, .command), c), .markJump(-1))
        XCTAssertEqual(TermKeys.decide(key(125, .command), c), .markJump(1))
    }

    func testComposingNeverIntercepts() {
        var c = TermKeyContext()
        c.composing = true
        c.parked = true
        c.isShell = false
        XCTAssertEqual(TermKeys.decide(key(36, .shift), c), .pass)
        XCTAssertEqual(TermKeys.decide(key(3, .command), c), .pass)
    }

    func testMarkNavigation() {
        XCTAssertEqual(TermMarkNav.target(lines: [3, 10, 20, 10], top: 12, rows: 5, dir: -1), 10)
        XCTAssertEqual(TermMarkNav.target(lines: [3, 10, 20], top: 12, rows: 5, dir: 1), 20)
        XCTAssertNil(TermMarkNav.target(lines: [3, 10, 20], top: 21, rows: 5, dir: 1))
        XCTAssertNil(TermMarkNav.target(lines: [], top: 0, rows: 5, dir: -1))
        XCTAssertEqual(TermMarkNav.target(lines: [12], top: 12, rows: 5, dir: -1), nil)
    }
}

final class TermLinksTests: XCTestCase {
    private func row(_ abs: Int, _ s: String, wrapped: Bool = false, pad: Int = 0) -> TermRow {
        var cells: [TermCellText] = []
        for ch in s {
            let w = ch.unicodeScalars.first.map { $0.value > 0x2e80 ? 2 : 1 } ?? 1
            cells.append(TermCellText(text: String(ch), width: w))
            if w == 2 { cells.append(TermCellText(text: "", width: 0)) }
        }
        cells += Array(repeating: TermCellText(text: "\u{0}", width: 1), count: pad)
        return TermRow(abs: abs, wrapped: wrapped, cells: cells)
    }

    func testUrlHitAndSpan() {
        let rows = [row(40, "see https://a.dev/x ok", pad: 10)]
        let hit = TermLinks.hit(rows: rows, rowIndex: 0, col: 8, cwd: nil)
        XCTAssertEqual(hit?.link.target, .url("https://a.dev/x"))
        XCTAssertEqual(hit?.spans, [TermLinkSpan(abs: 40, colStart: 4, colEnd: 19)])
        XCTAssertNil(TermLinks.hit(rows: rows, rowIndex: 0, col: 1, cwd: nil))
        XCTAssertNil(TermLinks.hit(rows: rows, rowIndex: 0, col: 20, cwd: nil))
    }

    func testSoftWrappedUrlGivesOneSpanPerRow() {
        let rows = [row(5, "go https://example.com/aa"), row(6, "bb/cc", wrapped: true, pad: 3)]
        let hit = TermLinks.hit(rows: rows, rowIndex: 1, col: 1, cwd: nil)
        XCTAssertEqual(hit?.link.target, .url("https://example.com/aabb/cc"))
        XCTAssertEqual(hit?.spans, [TermLinkSpan(abs: 5, colStart: 3, colEnd: 25), TermLinkSpan(abs: 6, colStart: 0, colEnd: 5)])
    }

    func testFileLinkResolvesAgainstCwdWithLineAndColumn() {
        let rows = [row(1, "error src/main.rs:12:3 bad", pad: 4)]
        let hit = TermLinks.hit(rows: rows, rowIndex: 0, col: 10, cwd: "/proj")
        XCTAssertEqual(hit?.link.target, .file(path: "/proj/src/main.rs", line: 12, col: 3))
        XCTAssertNil(TermLinks.hit(rows: rows, rowIndex: 0, col: 10, cwd: nil))
    }

    func testWideCharactersKeepColumnsAligned() {
        let rows = [row(1, "\u{4e2d}\u{6587} https://a.dev/z", pad: 2)]
        let hit = TermLinks.hit(rows: rows, rowIndex: 0, col: 8, cwd: nil)
        XCTAssertEqual(hit?.link.target, .url("https://a.dev/z"))
        XCTAssertEqual(hit?.spans.first?.colStart, 5)
        XCTAssertNil(TermLinks.hit(rows: rows, rowIndex: 0, col: 2, cwd: nil))
    }

    func testCopyJoinsHardCutUrlOnlyAtTheEdge() {
        let sel = "go https://example.com/aaaa/\nbbbb/cc done"
        XCTAssertEqual(TermLinksBridge.joinWrapped(sel, cols: 30), "go https://example.com/aaaa/bbbb/cc done")
        XCTAssertEqual(TermLinksBridge.joinWrapped(sel, cols: 80), sel)
        XCTAssertEqual(TermLinksBridge.joinWrapped("a\nb", uris: ["http://q/ab"], cols: 80), "ab")
    }
}

@MainActor
final class TermViewInputTests: XCTestCase {
    private func make(open: HubOpen = .shell(cwd: "/proj"), hub: RecHub = RecHub()) async -> (HubTerminalView, RecHub) {
        let view = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        view.start(hub: hub, owner: { nil }, plan: { _ in open })
        for _ in 0..<200 where view.pane == nil { try? await Task.sleep(nanoseconds: 5_000_000) }
        hub.emit(.ready(id: "p1", pid: 1, cwd: "/proj", replay: false))
        for _ in 0..<200 where !view.isLive { try? await Task.sleep(nanoseconds: 5_000_000) }
        return (view, hub)
    }

    func testCommandHoverUnderlinesLinkAndClickResolves() async {
        let (view, _) = await make()
        view.feed(text: "see https://a.dev/x ok\r\nsrc/main.rs:12:3\r\n")
        guard let size = view.cellSize() else { return XCTFail("no cell size") }
        let p = NSPoint(x: size.width * 8.5, y: view.bounds.maxY - size.height * 0.5)
        let hit = view.linkHit(local: p)
        XCTAssertEqual(hit?.link.target, .url("https://a.dev/x"))
        let q = NSPoint(x: size.width * 4.5, y: view.bounds.maxY - size.height * 1.5)
        XCTAssertEqual(view.linkHit(local: q)?.link.target, .file(path: "/proj/src/main.rs", line: 12, col: 3))
        XCTAssertNil(view.linkHit(local: NSPoint(x: size.width * 1.5, y: view.bounds.maxY - size.height * 0.5)))
        let g = view.geometry()
        XCTAssertEqual(g?.cols, view.terminalDimensions.cols)
        XCTAssertEqual(g?.rect(abs: (g?.topAbs ?? 0), colStart: 1, colEnd: 3)?.origin.y, 0)
    }

    func testAnImageKeyInAnAgentPaneReportsThePaste() async {
        let (view, _) = await make()
        var pastes = 0
        view.onAgentPaste = { pastes += 1 }
        view.run(.send(TermKeys.newline))
        XCTAssertEqual(pastes, 0)
        view.run(.send(TermKeys.agentImagePaste))
        XCTAssertEqual(pastes, 1)
    }

    func testGutterFollowsMarks() async {
        let (view, _) = await make()
        var d = HubMarks()
        d.finished = [HubCommand(id: 1, trusted: true, command: "ls", exitCode: 0, elapsedMs: 1, endedAt: 1, line: 2), HubCommand(id: 2, trusted: true, command: "x", exitCode: 1, elapsedMs: 1, endedAt: 2, line: 5)]
        d.bookmarks = [HubBookmark(id: 9, kind: "manual", line: 5, detail: "")]
        view.handle(.marks(d))
        XCTAssertEqual(view.overlay.gutter.map(\.kind), [.ok, .failed, .bookmark])
        XCTAssertEqual(view.overlay.gutter.map(\.abs), [2, 5, 5])
        XCTAssertTrue(view.overlay.hasContent)
    }

    func testPolicyKeysReachPaneAndMarkJumpScrolls() async {
        let (view, hub) = await make(open: .agent(preset: "claude", cwd: nil, model: nil))
        XCTAssertFalse(view.isShell)
        XCTAssertTrue(view.run(.send(TermKeys.newline)))
        XCTAssertEqual(hub.pane.flat, [0x0a])
        let (shell, shellHub) = await make()
        XCTAssertTrue(shell.isShell)
        XCTAssertTrue(shell.run(.bookmarkToggle))
        XCTAssertEqual(shellHub.pane.toggled.withLock { $0 }.count, 1)
        for i in 0..<120 { shell.feed(text: "line \(i)\r\n") }
        var d = HubMarks()
        d.finished = [HubCommand(id: 1, trusted: true, command: "ls", exitCode: 0, elapsedMs: 1, endedAt: 1, line: 10)]
        shell.handle(.marks(d))
        let before = shell.terminalContentSnapshot(region: .viewport)?.rows.first?.absoluteRow ?? -1
        XCTAssertTrue(shell.run(.markJump(-1)))
        let after = shell.terminalContentSnapshot(region: .viewport)?.rows.first?.absoluteRow ?? -1
        XCTAssertLessThan(after, before)
        XCTAssertEqual(after, 10)
        XCTAssertFalse(shell.run(.markJump(-1)))
    }

    func testImeReplayCommitsUtf8AndBackspaceIs7f() async {
        let (view, hub) = await make()
        view.setMarkedText("a", selectedRange: NSRange(location: 1, length: 0), replacementRange: NSRange(location: NSNotFound, length: 0))
        XCTAssertTrue(view.hasMarkedText())
        var c = TermKeyContext()
        c.composing = view.hasMarkedText()
        XCTAssertEqual(TermKeys.decide(TermKeyInput(keyCode: 36, mods: .shift), c), .pass)
        view.setMarkedText("\u{e0}", selectedRange: NSRange(location: 1, length: 0), replacementRange: NSRange(location: NSNotFound, length: 0))
        view.insertText("\u{e0}", replacementRange: NSRange(location: NSNotFound, length: 0))
        XCTAssertFalse(view.hasMarkedText())
        XCTAssertEqual(hub.pane.flat, Array("\u{e0}".utf8))
        view.insertText("\u{1ea5}\u{1ec7}", replacementRange: NSRange(location: NSNotFound, length: 0))
        XCTAssertEqual(hub.pane.flat, Array("\u{e0}\u{1ea5}\u{1ec7}".utf8))
        view.doCommand(by: #selector(NSResponder.deleteBackward(_:)))
        XCTAssertEqual(hub.pane.flat.last, 0x7f)
    }

    func testHiddenPaneReadPauseFollowsWindowWhenEnabled() async {
        HubTerminalView.pausesHiddenReads = true
        defer { HubTerminalView.pausesHiddenReads = false }
        let (view, hub) = await make()
        view.syncReadPause()
        XCTAssertEqual(hub.pane.paused.withLock { $0 }.last, true)
        let window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 700, height: 500), styleMask: [.titled], backing: .buffered, defer: true)
        window.contentView?.addSubview(view)
        XCTAssertEqual(hub.pane.paused.withLock { $0 }.last, false)
        view.isHidden = true
        view.syncReadPause()
        XCTAssertEqual(hub.pane.paused.withLock { $0 }.last, true)
        view.isHidden = false
        view.syncReadPause()
        XCTAssertEqual(hub.pane.paused.withLock { $0 }.last, false)
        window.contentView?.subviews.forEach { $0.removeFromSuperview() }
    }

    func testReadPauseIsOffByDefault() async {
        let (view, hub) = await make()
        view.syncReadPause()
        XCTAssertTrue(hub.pane.paused.withLock { $0 }.isEmpty)
    }

    func testFindStatusLabels() {
        XCTAssertNil(TermFindModel.label(.none))
        XCTAssertNil(TermFindModel.label(.found))
        XCTAssertEqual(TermFindModel.label(.matches(current: 2, total: 7, capped: false)), "2 / 7")
        XCTAssertEqual(TermFindModel.label(.matches(current: 2, total: 100, capped: true)), "2 / 100+")
        XCTAssertEqual(TermFindModel.label(.notFound), L.s("find.none"))
    }

    func testFindBarWiresDelegate() {
        final class D: TerminalFindBarDelegate {
            var text = 0, opts = 0, next: [Bool] = [], closed = 0
            func findBarSearchTextChanged(_ bar: any TerminalFindBar) { text += 1 }
            func findBarOptionsChanged(_ bar: any TerminalFindBar) { opts += 1 }
            func findBar(_ bar: any TerminalFindBar, findNext forward: Bool) { next.append(forward) }
            func findBarClose(_ bar: any TerminalFindBar) { closed += 1 }
        }
        let d = D()
        let bar = TermFindBar(theme: nil)
        bar.findBarDelegate = d
        bar.model.caseSensitive = true
        bar.model.onChange?()
        bar.model.onNext?(false)
        XCTAssertTrue(bar.model.handle(.submit))
        XCTAssertTrue(bar.model.handle(.cancel))
        XCTAssertFalse(bar.model.handle(.tab))
        XCTAssertEqual(d.opts, 1)
        XCTAssertEqual(d.next, [false, true])
        XCTAssertEqual(d.closed, 1)
        XCTAssertTrue(bar.options.caseSensitive)
        bar.searchText = "abc"
        XCTAssertEqual(bar.model.text, "abc")
    }

    func testSwiftTermSearchFindsTextInTheBuffer() async {
        let (view, _) = await make()
        view.feed(text: "alpha beta\r\ngamma alpha\r\n")
        XCTAssertTrue(view.findNext("gamma"))
        XCTAssertFalse(view.findNext("zzz"))
        view.clearSearch()
    }
}
