import XCTest
import OrreryBridge
@testable import FeatureDisk

@MainActor
final class PromptSearchTests: XCTestCase {
    private let sid = "11111111-2222-3333-4444-555555555555"

    private func progress(_ id: String, done: Int, total: Int, state: String? = nil, hits: Int = 1) -> String {
        let h = hits > 0 ? #"{"sessionId":"\#(sid)","cwd":"/w/app","cwdExists":true,"lastAt":"2026-12-16T10:00:00Z","matches":2,"snippets":["Fix the Login bug"]}"# : ""
        let st = state.map { #""\#($0)""# } ?? "null"
        return #"{"searchId":"\#(id)","hits":[\#(h)],"filesDone":\#(done),"filesTotal":\#(total),"state":\#(st)}"#
    }

    private func model(sent: Box) -> PromptSearchModel {
        let m = PromptSearchModel()
        m.makeId = { "s-1" }
        m.send = { sent.commands.append($0) }
        return m
    }

    final class Box { var commands: [ClientCommand] = [] }

    func testRunSendsStartAndGoesRunning() {
        let b = Box()
        let m = model(sent: b)
        m.query = "   "
        XCTAssertFalse(m.canRun)
        m.run()
        XCTAssertTrue(b.commands.isEmpty)
        m.query = " fix login "
        m.days = 7
        m.run()
        XCTAssertEqual(b.commands, [.promptSearchStart(searchId: "s-1", query: "fix login", days: 7, project: nil)])
        XCTAssertEqual(m.phase, .running)
    }

    func testProgressThenDone() {
        let m = model(sent: Box())
        m.query = "fix"
        m.run()
        m.apply(progress("s-1", done: 2, total: 5))
        XCTAssertEqual(m.phase, .running)
        XCTAssertEqual(m.hits.count, 1)
        XCTAssertEqual(m.progress, 0.4, accuracy: 0.0001)
        m.apply(progress("s-1", done: 5, total: 5, state: "done"))
        XCTAssertEqual(m.phase, .done)
        m.apply(progress("s-1", done: 5, total: 5, state: "capped"))
        XCTAssertEqual(m.phase, .capped)
    }

    func testOtherSearchIdAndStaleFeedAreIgnored() {
        let m = model(sent: Box())
        m.apply(progress("old", done: 1, total: 1, state: "done"))
        XCTAssertEqual(m.phase, .idle)
        m.query = "fix"
        m.run()
        m.apply(progress("other", done: 1, total: 1, state: "done"))
        XCTAssertEqual(m.phase, .running)
        XCTAssertTrue(m.hits.isEmpty)
    }

    func testCancelSendsCancelAndLateResultsAreDropped() {
        let b = Box()
        let m = model(sent: b)
        m.query = "fix"
        m.run()
        m.cancel()
        XCTAssertEqual(b.commands.last, .promptSearchCancel(searchId: "s-1"))
        XCTAssertEqual(m.phase, .cancelled)
        m.apply(progress("s-1", done: 5, total: 5, state: "done"))
        XCTAssertEqual(m.phase, .cancelled)
    }

    func testFailedStateAndNoHitsAreDistinct() {
        let m = model(sent: Box())
        m.query = "fix"
        m.run()
        m.apply(progress("s-1", done: 5, total: 5, state: "failed", hits: 0))
        XCTAssertEqual(m.phase, .failed)
        m.run()
        m.apply(progress("s-1", done: 5, total: 5, state: "done", hits: 0))
        XCTAssertEqual(m.phase, .done)
        XCTAssertTrue(m.hits.isEmpty)
    }

    func testStartDeadlineFailsWhenCoreNeverAnswers() async {
        let m = model(sent: Box())
        m.startDeadline = .milliseconds(50)
        m.query = "fix"
        m.run()
        XCTAssertEqual(m.phase, .running)
        try? await Task.sleep(for: .milliseconds(400))
        XCTAssertEqual(m.phase, .failed)
    }

    func testDeadlineExtendsOnProgressThenFailsWhenCoreStalls() async {
        let b = Box()
        let m = model(sent: b)
        m.startDeadline = .milliseconds(300)
        m.query = "fix"
        m.run()
        try? await Task.sleep(for: .milliseconds(200))
        m.apply(progress("s-1", done: 1, total: 5))
        try? await Task.sleep(for: .milliseconds(200))
        XCTAssertEqual(m.phase, .running)
        m.apply(progress("s-1", done: 2, total: 5))
        try? await Task.sleep(for: .milliseconds(700))
        XCTAssertEqual(m.phase, .failed)
        XCTAssertEqual(b.commands.last, .promptSearchCancel(searchId: "s-1"))
        m.run()
        XCTAssertEqual(m.phase, .running)
    }

    func testLeavingHistoryCancelsAndClearsTheSearch() {
        let b = Box()
        let h = HistoryModel()
        h.promptSearch.makeId = { "s-1" }
        h.promptSearch.send = { b.commands.append($0) }
        h.promptSearch.query = "fix"
        h.promptSearch.run()
        h.promptSearch.apply(progress("s-1", done: 1, total: 5))
        XCTAssertEqual(h.promptSearch.hits.count, 1)
        h.disappeared()
        XCTAssertEqual(b.commands.last, .promptSearchCancel(searchId: "s-1"))
        XCTAssertTrue(h.promptSearch.hits.isEmpty)
        XCTAssertEqual(h.promptSearch.phase, .idle)
    }

    func testTimelineIsParsedOnlyWhenItsInputsChange() {
        let h = HistoryModel()
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        h.update(sessions: [], spans: [], now: now)
        let base = h.timelineParses
        h.update(sessions: [], spans: [], now: now.addingTimeInterval(20))
        h.update(sessions: [], spans: [], now: now.addingTimeInterval(30))
        XCTAssertEqual(h.timelineParses, base)
        h.update(sessions: [], spans: [], now: now.addingTimeInterval(120))
        XCTAssertEqual(h.timelineParses, base + 1)
    }

    func testHighlightFoldsCaseAndMarksEveryTerm() {
        let terms = PromptHighlight.terms("FIX  login fix")
        XCTAssertEqual(terms, ["fix", "login"])
        let seg = PromptHighlight.segments("Fix the Login bug", terms: terms)
        XCTAssertEqual(seg.map(\.text), ["Fix", " the ", "Login", " bug"])
        XCTAssertEqual(seg.map(\.hit), [true, false, true, false])
        XCTAssertEqual(PromptHighlight.segments("nothing", terms: []).count, 1)
    }

    func testResumeReasonUsesCore() {
        let m = HistoryModel()
        m.hasTerminals = true
        let ok = PromptHit(sessionId: sid, cwd: "/w/app", lastAt: "2026-12-16T10:00:00Z", matches: 1, snippets: [])
        XCTAssertNil(m.promptResumeReason(ok))
        let gone = PromptHit(sessionId: sid, cwd: "/w/app", cwdExists: false, lastAt: "2026-12-16T10:00:00Z", matches: 1, snippets: [])
        XCTAssertEqual(m.promptResumeReason(gone), "history.resume.noFolder")
        let bad = PromptHit(sessionId: "x", cwd: "/w/app", lastAt: "2026-12-16T10:00:00Z", matches: 1, snippets: [])
        XCTAssertEqual(m.promptResumeReason(bad), "history.resume.noId")
        m.hasTerminals = false
        XCTAssertEqual(m.promptResumeReason(ok), "history.resume.noTerminals")
    }
}
