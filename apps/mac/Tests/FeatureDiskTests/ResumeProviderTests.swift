import XCTest
import OrreryBridge
@testable import FeatureDisk

final class ResumeProviderTests: XCTestCase {
    func testClaudeModels() {
        for m in ["claude-opus-4-7", "claude-sonnet-4", "Claude-Haiku-4", "opus", "sonnet[1m]", "haiku", "fable"] {
            XCTAssertEqual(ResumeProvider.infer(model: m), .claude, m)
        }
    }

    func testCodexModels() {
        for m in ["gpt-5.1", "gpt-6-luna", "o3", "o4-mini", "codex-mini-latest"] {
            XCTAssertEqual(ResumeProvider.infer(model: m), .codex, m)
        }
    }

    func testUnknownOrMissingModelIsNil() {
        for m in [nil, "", "  ", "mystery-1", "deepseek-chat"] { XCTAssertNil(ResumeProvider.infer(model: m), m ?? "nil") }
    }

    func testLiveProviderWinsAndOnlyClaudeCodexResume() {
        XCTAssertEqual(ResumeProvider.resolve(live: .codex, model: "claude-opus-4"), .codex)
        XCTAssertEqual(ResumeProvider.resolve(live: .claude, model: nil), .claude)
        XCTAssertNil(ResumeProvider.resolve(live: .shell, model: "claude-opus-4"))
        XCTAssertEqual(ResumeProvider.resolve(live: nil, model: "gpt-5"), .codex)
        XCTAssertNil(ResumeProvider.resolve(live: nil, model: nil))
    }

    func testFeedRecordCarriesModelIntoRow() throws {
        var st = MonitorState()
        let events = [
            #"{"type":"history.data","payload":{"sessions":[]}}"#,
            #"{"type":"history.added","payload":{"id":"a","title":"T","cwd":"/w","sessionId":"s1","model":"gpt-5","startedAt":"2026-12-01T10:00:00Z","endedAt":"2026-12-01T11:00:00Z"}}"#,
            #"{"type":"history.added","payload":{"id":"b","title":"U","cwd":"/w","sessionId":"s2","startedAt":"2026-12-01T10:00:00Z","endedAt":"2026-12-01T11:00:00Z"}}"#,
        ]
        for e in events { st.apply(MonitorWire.parse(#"{"events":[\#(e)]}"#)!) }
        let d = HistoryData.derive(sessions: [], spans: [], feed: st.history, now: Date(), timeZone: .current)
        XCTAssertEqual(d.all.first { $0.id == "a" }?.model, "gpt-5")
        XCTAssertNil(d.all.first { $0.id == "b" }?.model)
    }

    func testRecordedProviderBeatsModelGuess() throws {
        XCTAssertEqual(ResumeProvider.resolve(live: nil, recorded: .codex, model: "claude-opus-4"), .codex)
        XCTAssertEqual(ResumeProvider.resolve(live: .claude, recorded: .codex, model: nil), .claude)
        XCTAssertNil(ResumeProvider.resolve(live: nil, recorded: .shell, model: "gpt-5"))
        var st = MonitorState()
        let events = [
            #"{"type":"history.data","payload":{"sessions":[]}}"#,
            #"{"type":"history.added","payload":{"id":"c","title":"T","cwd":"/w","sessionId":"s3","provider":"codex","startedAt":"2026-12-01T10:00:00Z","endedAt":"2026-12-01T11:00:00Z"}}"#,
            #"{"type":"history.added","payload":{"id":"d","title":"U","cwd":"/w","sessionId":"s4","provider":"mystery","startedAt":"2026-12-01T10:00:00Z","endedAt":"2026-12-01T11:00:00Z"}}"#,
        ]
        for e in events { st.apply(MonitorWire.parse(#"{"events":[\#(e)]}"#)!) }
        let d = HistoryData.derive(sessions: [], spans: [], feed: st.history, now: Date(), timeZone: .current)
        XCTAssertEqual(d.all.first { $0.id == "c" }?.provider, .codex)
        XCTAssertEqual(d.all.first { $0.id == "d" }?.provider, .unknown)
        XCTAssertNil(ResumeProvider.resolve(live: nil, recorded: d.all.first { $0.id == "d" }?.provider, model: "claude-opus-4"))
    }
}
