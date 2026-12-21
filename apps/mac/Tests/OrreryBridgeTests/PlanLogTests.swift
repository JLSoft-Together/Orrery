import XCTest
@testable import OrreryBridge

enum PlanJSON {
    static func parse(_ s: String) -> JSONValue {
        try! JSONDecoder().decode(JSONValue.self, from: Data(s.utf8))
    }

    static func page(gen: String = "g1", items: String) -> JSONValue {
        parse(#"{"ok":true,"gen":"\#(gen)","older":null,"items":[\#(items)]}"#)
    }

    static let me1 = #"{"id":"u:10","seq":10,"k":"me","text":"hi","at":1000000}"#
    static let me2 = #"{"id":"u:90","seq":90,"k":"me","text":"next","at":2000000}"#
    static let ai = #"{"id":"a:20","seq":20,"k":"ai","text":"ok","at":1100000}"#
    static func plan(turn: Int, rev: Int = 0, done: Int = 1, total: Int = 3, at: Int = 1200000, extra: String = "") -> String {
        #"{"id":"p:\#(turn)","seq":\#(turn + 2),"rev":\#(rev),"at":\#(at),"k":"plan","source":"desktop","done":\#(done),"total":\#(total),"subagents_running":2,"items":[{"text":"Read","status":"done"},{"text":"Edit","status":"active"},{"text":"Test","status":"pending"},{"text":"Odd","status":"weird"},{"status":"done"}]\#(extra)}"#
    }
    static func files(turn: Int, at: Int = 1300000) -> String {
        #"{"id":"f:\#(turn)","seq":\#(turn + 1),"at":\#(at),"k":"files","root":"/p","files":[{"path":"/p/a.swift","add":5,"del":1},{"path":"/p/a.swift","add":9},{"path":"","add":1},{"path":"/p/b.swift","out":true}]}"#
    }
    static let unknown = #"{"id":"z:1","seq":1,"k":"hologram","text":"x"}"#
}

final class PlanLogTests: XCTestCase {
    func testParsesPlanAndFilesAndSkipsUnknown() {
        var log = PlanLog()
        XCTAssertTrue(log.apply(page: PlanJSON.page(items: [PlanJSON.me1, PlanJSON.ai, PlanJSON.unknown, PlanJSON.plan(turn: 1), PlanJSON.files(turn: 1)].joined(separator: ","))))
        let turns = log.turns()
        XCTAssertEqual(turns.count, 1)
        let t = turns[0]
        XCTAssertEqual(t.id, "1")
        XCTAssertEqual(t.plan?.steps.map(\.text), ["Read", "Edit", "Test", "Odd"])
        XCTAssertEqual(t.plan?.steps.map(\.status), [.done, .active, .pending, .pending])
        XCTAssertEqual(t.plan?.progress.label, "1/3")
        XCTAssertEqual(t.plan?.source, .desktop)
        XCTAssertEqual(t.files?.files.map(\.path), ["/p/a.swift", "/p/b.swift"])
        XCTAssertEqual(t.files?.added, 5)
        XCTAssertEqual(t.files?.removed, 1)
        XCTAssertEqual(t.files?.approx, true)
        XCTAssertEqual(t.at, 1200)
        XCTAssertNil(t.nextPromptAt)
    }

    func testNextPromptBoundsTurn() {
        var log = PlanLog()
        _ = log.apply(page: PlanJSON.page(items: [PlanJSON.me1, PlanJSON.plan(turn: 1), PlanJSON.me2, PlanJSON.plan(turn: 5, at: 2100000)].joined(separator: ",")))
        let turns = log.turns()
        XCTAssertEqual(turns.map(\.id), ["1", "5"])
        XCTAssertEqual(turns[0].nextPromptAt, 2000)
        XCTAssertNil(turns[1].nextPromptAt)
    }

    func testNewerRevReplacesOlderSameId() {
        var log = PlanLog()
        _ = log.apply(page: PlanJSON.page(items: PlanJSON.plan(turn: 1, rev: 1, done: 1)))
        _ = log.apply(page: PlanJSON.page(items: PlanJSON.plan(turn: 1, rev: 2, done: 2)))
        XCTAssertEqual(log.turns()[0].plan?.progress.done, 2)
        _ = log.apply(page: PlanJSON.page(items: PlanJSON.plan(turn: 1, rev: 1, done: 0)))
        XCTAssertEqual(log.turns()[0].plan?.progress.done, 2)
    }

    func testNewGenResetsEntries() {
        var log = PlanLog()
        _ = log.apply(page: PlanJSON.page(items: PlanJSON.plan(turn: 1)))
        _ = log.apply(page: PlanJSON.page(gen: "g2", items: PlanJSON.files(turn: 7)))
        XCTAssertEqual(log.turns().map(\.id), ["7"])
        XCTAssertNil(log.turns()[0].plan)
    }

    func testPollAppliesSameGenAndResetsOtherwise() {
        var log = PlanLog()
        _ = log.apply(page: PlanJSON.page(items: PlanJSON.plan(turn: 1, done: 1)))
        let ok = PlanJSON.parse(#"{"ok":true,"gen":"g1","items":[\#(PlanJSON.plan(turn: 1, rev: 1, done: 3))]}"#)
        XCTAssertEqual(log.apply(poll: ok), .applied)
        XCTAssertEqual(log.turns()[0].plan?.progress.done, 3)
        XCTAssertEqual(log.apply(poll: PlanJSON.parse(#"{"ok":true,"reset":true}"#)), .reset)
        XCTAssertFalse(log.isWatching)
        _ = log.apply(page: PlanJSON.page(items: PlanJSON.plan(turn: 1)))
        XCTAssertEqual(log.apply(poll: PlanJSON.parse(#"{"ok":true,"gen":"other","items":[]}"#)), .reset)
        XCTAssertEqual(log.apply(poll: PlanJSON.parse(#"{"ok":false}"#)), .reset)
    }

    func testFailedPageKeepsLog() {
        var log = PlanLog()
        XCTAssertFalse(log.apply(page: PlanJSON.parse(#"{"ok":false,"code":"empty"}"#)))
        XCTAssertTrue(log.turns().isEmpty)
    }

    func testSubagentsOnlyOnNewestPlan() {
        var log = PlanLog()
        _ = log.apply(page: PlanJSON.page(items: [PlanJSON.plan(turn: 1), PlanJSON.plan(turn: 4), PlanJSON.plan(turn: 9)].joined(separator: ",")))
        XCTAssertEqual(log.turns().compactMap { $0.plan?.subagentsRunning }, [0, 0, 2])
    }

    func testStaleAndProgress() {
        var log = PlanLog()
        _ = log.apply(page: PlanJSON.page(items: PlanJSON.plan(turn: 1)))
        XCTAssertEqual(log.progress(stale: true), PlanProgress(done: 1, total: 3, stale: true))
        XCTAssertTrue(log.turns(stale: true)[0].plan?.stale == true)
        XCTAssertNil(PlanLog().progress(stale: false))
    }
}

@MainActor
final class PlanFeedTests: XCTestCase {
    func request(_ stamp: String = "a", watch: Bool = true) -> PlanRequest {
        PlanRequest(id: "s1", cwd: "/p", watch: watch, stamp: stamp)
    }

    func testRefreshPagesThenSkipsSameStamp() async {
        let fake = FakeChannels()
        fake.set("ccm:chat", PlanJSON.page(items: [PlanJSON.me1, PlanJSON.plan(turn: 1)].joined(separator: ",")))
        let hub = ChannelHub(channels: fake)
        let feed = PlanFeed()
        feed.bind(hub)
        var progressed = 0
        feed.onProgress = { progressed += 1 }
        await feed.refresh(request())
        XCTAssertEqual(feed.progress(for: "s1", stale: false)?.label, "1/3")
        XCTAssertEqual(progressed, 1)
        XCTAssertEqual(fake.called("ccm:chat"), 1)
        await feed.refresh(request())
        XCTAssertEqual(fake.called("ccm:chat"), 1)
        let first = fake.calls[0].1.first?["op"]?.string
        XCTAssertEqual(first, "page")
        XCTAssertEqual(fake.calls[0].1.first?["agent"]?.string, "claude")
    }

    func testWatchedRefreshPollsAndFallsBackToPageOnReset() async {
        let fake = FakeChannels()
        fake.set("ccm:chat", PlanJSON.page(items: PlanJSON.plan(turn: 1)))
        let feed = PlanFeed()
        feed.bind(ChannelHub(channels: fake))
        await feed.refresh(request("a"))
        fake.set("ccm:chat", PlanJSON.parse(#"{"ok":true,"reset":true}"#))
        await feed.refresh(request("b"))
        let ops = fake.calls.compactMap { $0.1.first?["op"]?.string }
        XCTAssertEqual(ops, ["page", "poll", "page"])
    }

    func testScanDropsLogsOfRemovedTerminals() async {
        let fake = FakeChannels()
        fake.set("ccm:chat", PlanJSON.page(items: PlanJSON.plan(turn: 1)))
        let feed = PlanFeed()
        feed.bind(ChannelHub(channels: fake))
        await feed.refresh(request())
        XCTAssertNotNil(feed.logs["s1"])
        feed.scan([], live: [])
        XCTAssertNil(feed.logs["s1"])
    }

    func testCodexRequestStripsPrefix() {
        let r = PlanRequest(id: "codex:abc", codex: true, cwd: "/p", watch: false, stamp: "x")
        XCTAssertEqual(r.args(op: "page").first?["session"]?.string, "abc")
        XCTAssertEqual(r.args(op: "page").first?["agent"]?.string, "codex")
    }
}
