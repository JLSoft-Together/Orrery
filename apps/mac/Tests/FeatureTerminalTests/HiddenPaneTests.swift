import XCTest
import AppKit
import SwiftTerm
@testable import OrreryBridge
@testable import FeatureTerminal

@MainActor
final class HiddenPaneTests: XCTestCase {
    private func screen(_ v: TerminalView) -> String {
        v.terminalContentSnapshot(region: .viewport)?.rows.map(\.text).joined(separator: "\n") ?? ""
    }

    private func push(_ router: HotBytes, _ id: UInt64, _ text: String) {
        Array(text.utf8).withUnsafeBufferPointer { _ = router.deliver(id, $0) }
    }

    func testHiddenFeedHoldsBytesAndCatchesUpOnShow() {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let feed = PaneFeed(view: view, router: router)
        let id = feed.open()
        feed.setHidden(true)
        push(router, id, "alpha\r\n")
        push(router, id, "beta\r\n")
        XCTAssertFalse(screen(view).contains("alpha"))
        XCTAssertEqual(feed.held, 13)
        feed.setHidden(false)
        XCTAssertEqual(feed.held, 0)
        let s = screen(view)
        XCTAssertTrue(s.contains("alpha"))
        XCTAssertTrue(s.range(of: "alpha")!.lowerBound < s.range(of: "beta")!.lowerBound)
        push(router, id, "gamma")
        XCTAssertTrue(screen(view).contains("gamma"))
    }

    func testHiddenFeedFlushesOnTimer() async {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let feed = PaneFeed(view: view, router: router)
        let id = feed.open()
        feed.setHidden(true)
        push(router, id, "tick\r\n")
        XCTAssertEqual(feed.held, 6)
        try? await Task.sleep(for: .milliseconds(1400))
        XCTAssertEqual(feed.held, 0)
        XCTAssertTrue(screen(view).contains("tick"))
    }

    func testHiddenFeedFlushesAtCapAndOnTerminalQuery() {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let feed = PaneFeed(view: view, router: router)
        let id = feed.open()
        feed.setHidden(true)
        push(router, id, "q\u{1b}[c")
        XCTAssertEqual(feed.held, 0)
        push(router, id, "quiet\u{1b}[31m")
        XCTAssertGreaterThan(feed.held, 0)
        let big = [UInt8](repeating: 0x61, count: PaneFeed.hiddenCap)
        big.withUnsafeBufferPointer { _ = router.deliver(id, $0) }
        XCTAssertEqual(feed.held, 0)
    }

    func testAsksTerminalDetectsDaAndDsrOnly() {
        func ask(_ s: String) -> Bool { Array(s.utf8).withUnsafeBufferPointer { PaneFeed.asksTerminal($0) } }
        XCTAssertTrue(ask("\u{1b}[c"))
        XCTAssertTrue(ask("x\u{1b}[>0c"))
        XCTAssertTrue(ask("\u{1b}[6n"))
        XCTAssertFalse(ask("\u{1b}[31mred\u{1b}[0m"))
        XCTAssertFalse(ask("plain c n"))
    }

    func testViewWithoutWindowHoldsThenShowCatchesUp() async {
        let hub = FeedHub()
        let view = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        view.start(hub: hub, owner: { nil }, plan: { _ in .shell(cwd: nil) })
        for _ in 0..<100 where view.feeder?.paneId == nil || view.pane == nil { try? await Task.sleep(for: .milliseconds(20)) }
        guard let id = view.feeder?.paneId else { return XCTFail("no hot id") }
        XCTAssertEqual(view.feeder?.isHidden, true)
        push(HotBytes.shared, id, "away\r\n")
        XCTAssertFalse(screen(view).contains("away"))
        view.feeder?.setHidden(false)
        XCTAssertTrue(screen(view).contains("away"))
        view.close()
    }

    func testBookmarkToggleRaisesNotice() async {
        let hub = FeedHub()
        let view = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        var got: [TermNotice] = []
        view.onNotice = { got.append($0) }
        view.start(hub: hub, owner: { nil }, plan: { _ in .shell(cwd: nil) })
        for _ in 0..<100 where view.pane == nil { try? await Task.sleep(for: .milliseconds(20)) }
        hub.pane.toggleResult.withLock { $0 = HubBookmarkToggle(added: 3, removed: nil) }
        view.toggleBookmark(line: 1)
        hub.pane.toggleResult.withLock { $0 = HubBookmarkToggle(added: nil, removed: 3) }
        view.toggleBookmark(line: 1)
        hub.pane.toggleResult.withLock { $0 = HubBookmarkToggle(added: nil, removed: nil) }
        view.toggleBookmark(line: 1)
        XCTAssertEqual(got, [.bookmarkAdded, .bookmarkRemoved, .bookmarkFull])
        XCTAssertEqual(got.map(\.key), ["term.bookmark.added", "term.bookmark.removed", "term.bookmark.full"])
        view.close()
    }

    func testRemoteWakeReleasesDeferredTab() {
        let reg = TerminalRegistry()
        reg.deferSpawn(["a", "b"])
        reg.syncParked(["a", "b"], tabs: ["a", "b"])
        XCTAssertTrue(reg.isParked("a"))
        reg.syncParked(["b"], tabs: ["a", "b"])
        XCTAssertFalse(reg.isParked("a"))
        XCTAssertTrue(reg.isParked("b"))
        XCTAssertEqual(reg.deferredIds, ["b"])
    }
}
