import XCTest
import OrreryBridge
@testable import FeatureDisk

@MainActor
final class HistoryFeedTests: XCTestCase {
    private let utc = TimeZone(identifier: "UTC")!

    private func feed(_ events: [String]) -> HistoryFeed {
        var st = MonitorState()
        for e in events {
            let msg = MonitorWire.parse(#"{"events":[\#(e)]}"#)!
            st.apply(msg)
        }
        return st.history
    }

    private let record = #"{"type":"history.added","payload":{"id":"r1","title":"Fix login","cwd":"/w/app","sessionId":"11111111-2222-3333-4444-555555555555","startedAt":"2026-12-16T09:00:00Z","endedAt":"2026-12-16T09:30:00Z","inputTokens":100,"outputTokens":50,"cacheReadTokens":0,"subagents":0}}"#

    func testEventsFillTheFeed() {
        let f = feed([
            #"{"type":"history.data","payload":{"sessions":[]}}"#, record,
            #"{"type":"heatmap.data","payload":{"days":[{"day":"2026-12-16","hours":[0,0,0,0,0,0,0,0,0,4]}]}}"#,
        ])
        XCTAssertEqual(f.sessions.count, 1)
        XCTAssertTrue(f.loaded)
        XCTAssertNotNil(f.heatmap)
        XCTAssertFalse(f.isEmpty)
    }

    func testAddedBeforeLoadIsIgnoredAndDuplicatesReplace() {
        XCTAssertTrue(feed([record]).sessions.isEmpty)
        XCTAssertEqual(feed([#"{"type":"history.data","payload":{"sessions":[]}}"#, record, record]).sessions.count, 1)
    }

    func testDeriveMergesEndedSessionsAndCoreHeat() {
        let f = feed([
            #"{"type":"history.data","payload":{"sessions":[]}}"#, record,
            #"{"type":"heatmap.data","payload":{"days":[{"day":"2026-12-16","hours":[0,0,0,0,0,0,0,0,0,4]}]}}"#,
            #"{"type":"toolstats.data","payload":{"days":7,"project":null,"projects":[],"tools":[{"name":"Bash","n":10,"errors":2}],"skills":[],"agents":[],"mcp":[],"used30":{"skills":[],"mcp":[]}}}"#,
        ])
        let live = [HistorySession(id: "t1", title: "Live", project: "orrery", status: .working, startedAt: "2026-12-16T10:00:00Z", endedAt: nil)]
        let d = HistoryData.derive(sessions: live, spans: [], feed: f, now: Format.date("2026-12-16T11:00:00Z")!, timeZone: utc)
        XCTAssertEqual(d.all.map(\.id), ["t1", "r1"])
        XCTAssertEqual(d.all[1].project, "app")
        XCTAssertEqual(d.all[1].minutes, 30)
        XCTAssertTrue(d.coreHeat)
        XCTAssertEqual(d.heat.total, 4)
        XCTAssertEqual(d.heat.peak?.hour, 9)
        XCTAssertTrue(d.coreTools)
        XCTAssertEqual(d.tools.first?.errorRate, 0.2)
        XCTAssertEqual(d.totalCalls, 10)
    }

    func testEmptyFeedKeepsLocalDerive() {
        let d = HistoryData.derive(sessions: [], spans: [], feed: HistoryFeed(), now: Date(), timeZone: utc)
        XCTAssertFalse(d.coreHeat)
        XCTAssertTrue(d.all.isEmpty)
    }

    func testSearchFoldsMarksAndResumeNeedsAgentSessionId() {
        let m = HistoryModel(timeZone: utc)
        let f = feed([#"{"type":"history.data","payload":{"sessions":[]}}"#, record])
        m.update(sessions: [], spans: [], feed: f)
        m.search = "FIX log"
        XCTAssertEqual(m.shown.map(\.id), ["r1"])
        m.search = "zzz"
        XCTAssertTrue(m.shown.isEmpty)
        m.search = ""
        let row = m.data.all[0]
        XCTAssertNil(m.resumeState(row)?.reason)
        var noId = row
        noId.sessionId = "x"
        XCTAssertEqual(HistoryResume.state(for: noId, hasTerminals: true)?.reason, "noId")
        XCTAssertEqual(HistoryResume.state(for: row, hasTerminals: false)?.reason, "noTerminals")
        XCTAssertEqual(HistoryResume.reasonKey(HistoryResume.state(for: noId, hasTerminals: true)), "history.resume.noId")
    }

    func testRecapSumsPeriodWithoutInventingTokens() {
        let b = UsageBucket(key: "k", day: "2026-12-16", model: "claude-opus-4-5", project: "/w/app", messages: 3, input: 1000, output: 500, cacheRead: 2000)
        let usage = UsageSnapshot(buckets: [b])
        let f = feed([#"{"type":"history.data","payload":{"sessions":[]}}"#, record])
        let now = Format.date("2026-12-16T12:00:00Z")!
        let r = RecapModel(usage: usage, feed: f, zone: utc, now: now)
        XCTAssertEqual(r.day, "2026-12-16")
        XCTAssertEqual(r.result?.recap.tokens.input, 1000)
        XCTAssertEqual(r.result?.recap.tokens.shown, 1500)
        XCTAssertEqual(r.result?.recap.projects.first?.id, "app")
        XCTAssertEqual(r.result?.recap.ended.map(\.id), ["r1"])
        XCTAssertTrue(r.hasData)
        XCTAssertTrue(r.csv!.hasPrefix("\u{FEFF}title,cwd,branch"))
        XCTAssertTrue(r.csv!.contains("Fix login"))
        XCTAssertTrue(r.markdown!.contains("| app |"))
        XCTAssertTrue(r.isToday)
        r.step(1)
        XCTAssertEqual(r.day, "2026-12-16")
        r.step(-1)
        XCTAssertEqual(r.day, "2026-12-15")
        XCTAssertFalse(r.hasData)
        XCTAssertTrue(r.markdown!.contains("**"))
        XCTAssertFalse(r.markdown!.contains("$0.00 ("))
        r.span = .week
        XCTAssertEqual(r.result?.recap.days.count, 7)
    }

    func testRecapDayShiftHandlesMonthEnds() {
        XCTAssertEqual(RecapInput.shift("2026-12-01", by: -1, zone: utc), "2026-11-30")
        XCTAssertEqual(RecapInput.shift("2026-02-28", by: 1, zone: utc), "2026-03-01")
    }

    func testUnusedItemsNeedStatusAndStatsThenListIdleOnes() {
        let model = HistoryModel(timeZone: utc)
        let stats = feed([#"{"type":"toolstats.data","payload":{"days":30,"project":null,"projects":[],"tools":[],"skills":[],"agents":[],"mcp":[],"used30":{"skills":["alpha"],"mcp":["my server"]}}}"#])
        model.update(sessions: [], spans: [], feed: stats)
        XCTAssertTrue(model.unused.isEmpty)
        model.setExtStatus(#"{"configured":[{"name":"my server","scopes":["user"]},{"name":"idle","scopes":["project"]}],"skills":{"user":["alpha","beta"],"project":[]}}"#)
        XCTAssertEqual(model.unused.map(\.name), ["idle", "beta"])
        XCTAssertEqual(model.unused.map(\.kind), ["mcp", "skill"])
        model.setExtStatus(nil)
        XCTAssertTrue(model.unused.isEmpty)
    }

    func testUnusedItemIdIncludesScope() {
        let model = HistoryModel(timeZone: utc)
        let stats = feed([#"{"type":"toolstats.data","payload":{"days":30,"project":null,"projects":[],"tools":[],"skills":[],"agents":[],"mcp":[],"used30":{"skills":[],"mcp":[]}}}"#])
        model.update(sessions: [], spans: [], feed: stats)
        model.setExtStatus(#"{"configured":[{"name":"dup","scopes":["user"]},{"name":"dup","scopes":["project"]}],"skills":{"user":[],"project":[]}}"#)
        XCTAssertEqual(model.unused.map(\.id), ["mcp:dup:user", "mcp:dup:project"])
        XCTAssertEqual(Set(model.unused.map(\.id)).count, 2)
    }
}
