import XCTest
import AppKit
import SwiftTerm
import OrreryUI
import Synchronization
@testable import OrreryBridge
@testable import FeatureTerminal

final class FeedPane: HubPane {
    let detached = Mutex(0)
    let killed = Mutex(0)
    let paused = Mutex<[Bool]>([])
    let inputs = Mutex<[[UInt8]]>([])
    func input(_ bytes: [UInt8]) -> Bool {
        inputs.withLock { $0.append(bytes) }
        return true
    }
    func resize(cols: Int, rows: Int) {}
    func detach() { detached.withLock { $0 += 1 } }
    func kill() { killed.withLock { $0 += 1 } }
    func bookmarks() -> [HubBookmark] { [] }
    let toggleResult = Mutex<HubBookmarkToggle?>(nil)
    func toggleBookmark(line: Int) -> HubBookmarkToggle? { toggleResult.withLock { $0 } }
    func setReadPaused(_ value: Bool) { paused.withLock { $0.append(value) } }
}

final class FeedHub: TerminalHub {
    let pane = FeedPane()
    let hotIds = Mutex<[UInt64]>([])
    let cont = Mutex<AsyncStream<HubEvent>.Continuation?>(nil)

    func open(_ what: HubOpen, cols: Int, rows: Int) async -> HubSession? {
        let (events, c) = AsyncStream.makeStream(of: HubEvent.self)
        cont.withLock { $0 = c }
        return HubSession(pane: pane, events: events)
    }

    func openHot(_ what: HubOpen, cols: Int, rows: Int, paneId: UInt64) async -> HubSession? {
        hotIds.withLock { $0.append(paneId) }
        return await open(what, cols: cols, rows: rows)
    }

    func ownerOf(_ pid: Int) async -> String? { nil }
    func sendKeys(owner: String, bytes: [UInt8]) async -> Bool { true }
    func menuChoices(owner: String) async -> HubMenu? { nil }
    func answerMenu(owner: String, item: Int) async -> Bool { true }
}

@MainActor
final class PaneFeedTests: XCTestCase {
    private func screen(_ v: TerminalView) -> String {
        v.terminalContentSnapshot(region: .viewport)?.rows.map(\.text).joined(separator: "\n") ?? ""
    }

    func testBytesFromTheRouterLandInTheViewInOrder() {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let feed = PaneFeed(view: view, router: router)
        let id = feed.open()
        XCTAssertEqual(router.count, 1)
        let bytes = Array("hello \u{e9}".utf8)
        let cut = bytes.count - 1
        bytes[..<cut].withUnsafeBufferPointer { XCTAssertTrue(router.deliver(id, $0)) }
        bytes[cut...].withUnsafeBufferPointer { XCTAssertTrue(router.deliver(id, $0)) }
        XCTAssertTrue(screen(view).contains("hello \u{e9}"))
        XCTAssertEqual(feed.chunks, 2)
        XCTAssertEqual(feed.bytes, bytes.count)
    }

    func testCloseStopsDeliveryAndReleasesTheHandler() {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let feed = PaneFeed(view: view, router: router)
        let id = feed.open()
        feed.close()
        XCTAssertEqual(router.count, 0)
        XCTAssertNil(feed.paneId)
        Array("late".utf8).withUnsafeBufferPointer { XCTAssertFalse(router.deliver(id, $0)) }
        XCTAssertFalse(screen(view).contains("late"))
        feed.close()
    }

    func testViewGoneBeforeBytesIsSafe() {
        let router = HotBytes()
        var view: TerminalView? = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let feed = PaneFeed(view: view!, router: router)
        let id = feed.open()
        view = nil
        Array("x".utf8).withUnsafeBufferPointer { _ = router.deliver(id, $0) }
        XCTAssertLessThanOrEqual(feed.bytes, 1)
        feed.close()
    }

    func testIoThreadFeedsWhileMainReadsTheScreen() async {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let feed = PaneFeed(view: view, router: router)
        let id = feed.open()
        let line = Array("0123456789abcdef0123456789abcdef\r\n".utf8)
        await Task.detached {
            for _ in 0..<2000 {
                line.withUnsafeBufferPointer { _ = router.deliver(id, $0) }
            }
        }.value
        for _ in 0..<50 { _ = screen(view) }
        XCTAssertEqual(feed.bytes, line.count * 2000)
        XCTAssertTrue(screen(view).contains("0123456789abcdef"))
    }

    func testHubViewOpensHotAndClosingUnregisters() async {
        let before = HotBytes.shared.count
        let hub = FeedHub()
        let view = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        view.start(hub: hub, owner: { nil }, plan: { _ in .shell(cwd: nil) })
        for _ in 0..<100 where view.feeder?.paneId == nil || hub.pane.detached.withLock({ $0 }) < 0 {
            try? await Task.sleep(for: .milliseconds(20))
        }
        for _ in 0..<100 where hub.hotIds.withLock({ $0 }).isEmpty {
            try? await Task.sleep(for: .milliseconds(20))
        }
        let ids = hub.hotIds.withLock { $0 }
        XCTAssertEqual(ids.count, 1)
        XCTAssertEqual(ids.first, view.feeder?.paneId)
        XCTAssertEqual(HotBytes.shared.count, before + 1)
        view.feeder?.setHidden(false)
        Array("from-core\r\n".utf8).withUnsafeBufferPointer { _ = HotBytes.shared.deliver(ids[0], $0) }
        XCTAssertTrue(screen(view).contains("from-core"))
        view.close()
        XCTAssertEqual(HotBytes.shared.count, before)
        XCTAssertEqual(hub.pane.killed.withLock { $0 }, 1)
    }

    func testEventDataStillFeedsWhenTheHubHasNoHotPath() {
        let view = HubTerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        view.handle(.data(Array("via-event\r\n".utf8)))
        XCTAssertTrue(screen(view).contains("via-event"))
    }

    func testThemeAndFontApplyFromTokens() {
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 640, height: 400))
        let p = ThemeId.galaxy.palette
        TermTheme.apply(p, to: view)
        XCTAssertEqual(view.nativeBackgroundColor, p.terminal.background.nsColor)
        XCTAssertEqual(view.nativeForegroundColor, p.terminal.foreground.nsColor)
        TermTheme.applyFont(size: 15, to: view)
        XCTAssertEqual(view.font.pointSize, 15)
    }
}

@MainActor
final class PaneFeedPerfTests: XCTestCase {
    private var perf: Bool { ProcessInfo.processInfo.environment["ORRERY_PERF"] == "1" }

    private func cpuSeconds() -> Double {
        var t = timespec()
        clock_gettime(CLOCK_PROCESS_CPUTIME_ID, &t)
        return Double(t.tv_sec) + Double(t.tv_nsec) / 1e9
    }

    func testTypingEchoToScreenUnderSixteenMilliseconds() {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 800, height: 500))
        let feed = PaneFeed(view: view, router: router)
        let id = feed.open()
        var times: [Double] = []
        for i in 0..<200 {
            let ch = [UInt8(97 + i % 26)]
            let t0 = DispatchTime.now().uptimeNanoseconds
            ch.withUnsafeBufferPointer { _ = router.deliver(id, $0) }
            _ = view.terminalContentSnapshot(region: .viewport)
            times.append(Double(DispatchTime.now().uptimeNanoseconds - t0) / 1e6)
        }
        times.sort()
        let p95 = times[Int(Double(times.count) * 0.95)]
        print("S2_MAC_TYPE p50=\(times[times.count / 2]) p95=\(p95) max=\(times.last!)")
        if perf { XCTAssertLessThan(p95, 16) }
    }

    func testFloodThroughput() async {
        let router = HotBytes()
        let view = TerminalView(frame: NSRect(x: 0, y: 0, width: 800, height: 500))
        let feed = PaneFeed(view: view, router: router)
        let id = feed.open()
        let unit = Array("\u{1b}[32mline of colored output 0123456789\u{1b}[0m\r\n".utf8)
        let chunk = Array([[UInt8]](repeating: unit, count: 64 * 1024 / unit.count + 1).joined())
        let rounds = 160
        let t0 = DispatchTime.now().uptimeNanoseconds
        await Task.detached {
            for _ in 0..<rounds { chunk.withUnsafeBufferPointer { _ = router.deliver(id, $0) } }
        }.value
        let secs = Double(DispatchTime.now().uptimeNanoseconds - t0) / 1e9
        let mib = Double(chunk.count * rounds) / 1048576
        print("S2_MAC_FLOOD \(mib) MiB in \(secs) s = \(mib / secs) MiB/s")
        XCTAssertEqual(feed.bytes, chunk.count * rounds)
        #if DEBUG
        let floor = 10.0
#else
        let floor = 100.0
#endif
        if perf { XCTAssertGreaterThan(mib / secs, floor) }
    }

    func testIdleHiddenPanesUseUnderOnePercentCpu() async {
        var views: [TerminalView] = []
        for _ in 0..<6 {
            let v = TerminalView(frame: NSRect(x: 0, y: 0, width: 800, height: 500))
            v.isHidden = true
            v.feed(text: "idle\r\n")
            views.append(v)
        }
        try? await Task.sleep(for: .milliseconds(300))
        let c0 = cpuSeconds()
        let w0 = DispatchTime.now().uptimeNanoseconds
        try? await Task.sleep(for: .seconds(2))
        let used = (cpuSeconds() - c0) / (Double(DispatchTime.now().uptimeNanoseconds - w0) / 1e9) * 100
        print("S2_MAC_IDLE cpu=\(used)%")
        if perf { XCTAssertLessThan(used, 1) }
        XCTAssertEqual(views.count, 6)
    }
}
