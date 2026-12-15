import XCTest
@testable import OrreryBridge

final class Round7Tests: XCTestCase {
    func iso(_ d: Date) -> String { ISO8601DateFormatter().string(from: d) }

    func testQuotaForecastOnlyWithRealReset() {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let reset = now.addingTimeInterval(2.5 * 3600)
        let w = LimitWindow(usedPct: 80, resetsAt: iso(reset))
        let full = QuotaForecast.fullAt(w, now: now)
        XCTAssertNotNil(full)
        XCTAssertLessThan(full!, reset)
        XCTAssertNil(QuotaForecast.fullAt(LimitWindow(usedPct: 80), now: now))
        XCTAssertNil(QuotaForecast.fullAt(LimitWindow(usedPct: 10, resetsAt: iso(reset)), now: now))
        XCTAssertNil(QuotaForecast.fullAt(LimitWindow(usedPct: 100, resetsAt: iso(reset)), now: now))
    }

    func span(_ id: String, _ term: String, _ path: String, _ access: ToolAccess = .edit) -> ToolSpan {
        ToolSpan(id: id, terminalId: term, agentId: "\(term):main", tool: "Edit", start: "2026-12-15T01:00:00Z", path: path, access: access)
    }

    func testClashFinderSharedEditsOnly() {
        var state = MonitorState(snapshot: MonitorSnapshot(terminals: [
            TerminalSession(id: "a", title: "A", cwd: "/r", status: .working),
            TerminalSession(id: "b", title: "B", cwd: "/r", status: .working),
            TerminalSession(id: "c", title: "C", cwd: "/r", status: .done),
        ], agents: []))
        for s in [span("1", "a", "/r/x.swift"), span("2", "b", "/r/x.swift"), span("3", "b", "/r/y.swift", .read), span("4", "a", "/r/y.swift"), span("5", "c", "/r/z.swift"), span("6", "a", "/r/z.swift")] {
            state.apply(.toolSpan(s))
        }
        let hits = ClashFinder.find(session: "a", state: state, ignored: [])
        XCTAssertEqual(hits.map(\.path), ["/r/x.swift"])
        XCTAssertEqual(hits.first?.others, ["B"])
        XCTAssertTrue(ClashFinder.find(session: "a", state: state, ignored: ["/r/x.swift"]).isEmpty)
    }

    func testTextSearchFoldsVietnamese() {
        XCTAssertTrue(TextSearch.matches("dang", in: "Đăng nhập"))
        XCTAssertTrue(TextSearch.matches("nhap dang", in: "Đăng nhập"))
        XCTAssertFalse(TextSearch.matches("xyz", in: "Đăng nhập"))
    }

    func testReplyBytesEndWithEnter() {
        let bytes = HubPaneInput.replyBytes("yes")
        XCTAssertEqual(bytes.last, 13)
        XCTAssertEqual(bytes.filter { $0 == 13 }.count, 1)
    }

    func testChannelErrorAndFake() async {
        XCTAssertEqual(ChannelError.from(text: "not ported: ccm:x"), .notPorted("ccm:x"))
        XCTAssertEqual(ChannelError.from(text: "boom"), .failed("boom"))
        let fake = FakeChannels(["ccm:a": .number(1)])
        if case .success(let v) = await fake.call("ccm:a", []) { XCTAssertEqual(v.int, 1) } else { XCTFail() }
        if case .failure(let e) = await MissingChannels().call("ccm:b", []) { XCTAssertEqual(e, .notPorted("ccm:b")) } else { XCTFail() }
        XCTAssertEqual(fake.called("ccm:a"), 1)
    }
}
