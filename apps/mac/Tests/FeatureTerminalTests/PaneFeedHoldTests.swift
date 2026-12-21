import XCTest
import AppKit
import SwiftTerm
@testable import OrreryBridge
@testable import FeatureTerminal

@MainActor
final class PaneFeedHoldTests: XCTestCase {
    private func screen(_ v: TerminalView) -> String {
        v.terminalContentSnapshot(region: .viewport)?.rows.map(\.text).joined(separator: "\n") ?? ""
    }

    private func push(_ router: HotBytes, _ id: UInt64, _ text: String) {
        Array(text.utf8).withUnsafeBufferPointer { _ = router.deliver(id, $0) }
    }

    private func ask(_ s: String) -> Bool { PaneFeed.asksTerminal(Array(s.utf8)) }

    private func visibleNumbers(_ v: TerminalView) -> [Int] {
        screen(v).split(separator: "\n").compactMap { line in
            let t = line.trimmingCharacters(in: .whitespaces)
            guard t.hasPrefix("L"), let n = Int(t.dropFirst()) else { return nil }
            return n
        }
    }

    private func newFeed() -> (HotBytes, TerminalView, PaneFeed, UInt64) {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let feed = PaneFeed(view: view, router: router)
        return (router, view, feed, feed.open())
    }

    private func assertConsecutive(_ v: TerminalView, last: Int) {
        let nums = visibleNumbers(v)
        XCTAssertGreaterThan(nums.count, 5)
        XCTAssertEqual(nums.last, last)
        for (a, b) in zip(nums, nums.dropFirst()) { XCTAssertEqual(b, a + 1) }
    }

    func testTimerStillFlushesAfterQueryFlush() async {
        let (router, view, feed, id) = newFeed()
        feed.setHidden(true)
        push(router, id, "a\u{1b}[c")
        XCTAssertEqual(feed.held, 0)
        push(router, id, "later\r\n")
        XCTAssertGreaterThan(feed.held, 0)
        try? await Task.sleep(for: .milliseconds(1500))
        XCTAssertEqual(feed.held, 0)
        XCTAssertTrue(screen(view).contains("later"))
    }

    func testTimerStillFlushesAfterCapFlush() async {
        let (router, view, feed, id) = newFeed()
        feed.setHidden(true)
        let big = [UInt8](repeating: 0x61, count: PaneFeed.hiddenCap)
        big.withUnsafeBufferPointer { _ = router.deliver(id, $0) }
        XCTAssertEqual(feed.held, 0)
        push(router, id, "\r\nafter-cap\r\n")
        XCTAssertGreaterThan(feed.held, 0)
        try? await Task.sleep(for: .milliseconds(1500))
        XCTAssertEqual(feed.held, 0)
        XCTAssertTrue(screen(view).contains("after-cap"))
    }

    func testQuerySplitAcrossChunksFlushes() {
        let (router, _, feed, id) = newFeed()
        feed.setHidden(true)
        push(router, id, "x\u{1b}[")
        XCTAssertGreaterThan(feed.held, 0)
        push(router, id, "c")
        XCTAssertEqual(feed.held, 0)
        push(router, id, "y\u{1b}")
        push(router, id, "[6")
        XCTAssertGreaterThan(feed.held, 0)
        push(router, id, "n")
        XCTAssertEqual(feed.held, 0)
        push(router, id, "\u{1b}]11;")
        XCTAssertGreaterThan(feed.held, 0)
        push(router, id, "?\u{07}")
        XCTAssertEqual(feed.held, 0)
    }

    func testAsksTerminalForms() {
        XCTAssertTrue(ask("\u{1b}[c"))
        XCTAssertTrue(ask("\u{1b}[>0c"))
        XCTAssertTrue(ask("\u{1b}[6n"))
        XCTAssertTrue(ask("\u{1b}[?6n"))
        XCTAssertTrue(ask("\u{1b}]10;?\u{07}"))
        XCTAssertTrue(ask("\u{1b}]11;?\u{07}"))
        XCTAssertTrue(ask("\u{1b}]11;?\u{1b}\\"))
        XCTAssertTrue(ask("\u{1b}[18t"))
        XCTAssertTrue(ask("\u{1b}[?2026$p"))
        XCTAssertTrue(ask("\u{1b}[4$p"))
        XCTAssertTrue(ask("\u{1b}[>q"))
        XCTAssertTrue(ask("\u{1b}[>0q"))
        XCTAssertTrue(ask("\u{1b}[?u"))
        XCTAssertFalse(ask("\u{1b}[31mred\u{1b}[0m"))
        XCTAssertFalse(ask("\u{1b}[2 q"))
        XCTAssertFalse(ask("\u{1b}[1u"))
        XCTAssertFalse(ask("\u{1b}]0;title\u{07}"))
        XCTAssertFalse(ask("\u{1b}]11;#112233\u{07}"))
        XCTAssertFalse(ask("\u{1b}[?25h"))
        XCTAssertFalse(ask("plain c n t p"))
    }

    func testScanCarriesTailAcrossChunks() {
        func scan(_ a: String, _ b: String) -> Bool {
            let first = PaneFeed.scan(tail: [], chunk: Array(a.utf8))
            XCTAssertFalse(first.asks)
            return PaneFeed.scan(tail: first.tail, chunk: Array(b.utf8)).asks
        }
        XCTAssertTrue(scan("a\u{1b}[", "c"))
        XCTAssertTrue(scan("a\u{1b}[6", "n"))
        XCTAssertTrue(scan("\u{1b}", "[18t"))
        XCTAssertTrue(scan("\u{1b}]1", "0;?\u{07}"))
        XCTAssertTrue(scan("\u{1b}]11;", "?\u{1b}\\"))
        XCTAssertTrue(scan("\u{1b}[?2026", "$p"))
        XCTAssertTrue(scan("\u{1b}[>", "q"))
        XCTAssertTrue(scan("\u{1b}[?", "u"))
        XCTAssertFalse(scan("\u{1b}[3", "1m"))
        let long = String(repeating: "x", count: 100)
        let dropped = PaneFeed.scan(tail: [], chunk: Array("\u{1b}[\(long)".utf8))
        XCTAssertTrue(dropped.tail.isEmpty)
    }

    func testShowDrainsInOrderAcrossBlocks() {
        let (router, view, feed, id) = newFeed()
        feed.setHidden(true)
        let total = 80_000
        var bytes: [UInt8] = []
        for i in 0..<total { bytes.append(contentsOf: Array(String(format: "L%06d\r\n", i).utf8)) }
        XCTAssertGreaterThan(bytes.count, PaneFeed.drainBlock * 2)
        bytes.withUnsafeBufferPointer { _ = router.deliver(id, $0) }
        XCTAssertEqual(feed.held, bytes.count)
        feed.setHidden(false)
        XCTAssertEqual(feed.held, 0)
        assertConsecutive(view, last: total - 1)
    }

    func testConcurrentPushWhileShowKeepsOrder() async {
        let (router, view, feed, id) = newFeed()
        feed.setHidden(true)
        let half = 60_000
        var first: [UInt8] = []
        for i in 0..<half { first.append(contentsOf: Array(String(format: "L%06d\r\n", i).utf8)) }
        first.withUnsafeBufferPointer { _ = router.deliver(id, $0) }
        let task = Task.detached {
            for start in stride(from: half, to: half * 2, by: 500) {
                var out: [UInt8] = []
                for i in start..<(start + 500) { out.append(contentsOf: Array(String(format: "L%06d\r\n", i).utf8)) }
                out.withUnsafeBufferPointer { _ = router.deliver(id, $0) }
            }
        }
        feed.setHidden(false)
        await task.value
        XCTAssertEqual(feed.held, 0)
        assertConsecutive(view, last: half * 2 - 1)
    }
}
