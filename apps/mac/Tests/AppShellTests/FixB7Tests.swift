import XCTest
import OrreryBridge
import OrreryUI
import FeatureDisk
import FeatureLaunch
import FeatureWorkspace
@testable import Router
@testable import AppShell

@MainActor
final class FixB7Tests: XCTestCase {
    private func app(_ suite: String) -> AppModel {
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        return AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
    }

    static func sid(_ id: String) -> String { "12345678-1234-1234-1234-12345678000" + String(["c": 1, "x": 2, "n": 3, "q": 4][id] ?? 9) }

    private func record(_ id: String, model: String?) -> String {
        let m = model.map { #","model":"\#($0)""# } ?? ""
        return #"{"type":"history.added","payload":{"id":"\#(id)","title":"T\#(id)","cwd":"/w/a","sessionId":"\#(Self.sid(id))"\#(m),"startedAt":"2026-12-01T10:00:00Z","endedAt":"2026-12-01T11:00:00Z"}}"#
    }

    private func load(_ a: AppModel, _ records: [String]) {
        var st = MonitorState()
        for e in [#"{"type":"history.data","payload":{"sessions":[]}}"#] + records { st.apply(MonitorWire.parse(#"{"events":[\#(e)]}"#)!) }
        a.history.update(sessions: [], spans: [], feed: st.history)
    }

    func testResumeListUsesModelProviderAndHidesUnknown() {
        let a = app("fixb7.list")
        load(a, [record("c", model: "claude-opus-4"), record("x", model: "gpt-5"), record("n", model: nil), record("q", model: "mystery")])
        let list = a.resumeList(for: "/w/a")
        let commands = Dictionary(uniqueKeysWithValues: list.items.map { ($0.id, $0.command) })
        XCTAssertEqual(commands["c"], "claude --resume \(Self.sid("c"))")
        XCTAssertEqual(commands["x"], "codex resume \(Self.sid("x"))")
        XCTAssertNil(commands["n"])
        XCTAssertNil(commands["q"])
    }

    func testResumeHistoryWithoutProviderToastsAndOpensNothing() {
        let a = app("fixb7.history")
        a.workspace.layout = WorkspaceLayout()
        load(a, [record("n", model: nil), record("x", model: "o4-mini")])
        a.wireHistoryResume()
        let unknown = a.history.data.all.first { $0.id == "n" }!
        a.history.resume(unknown)
        XCTAssertTrue(a.workspace.layout.allTabs.isEmpty)
        XCTAssertEqual(a.toast?.title, L.s("history.resume.noProvider"))
        let codex = a.history.data.all.first { $0.id == "x" }!
        a.history.resume(codex)
        XCTAssertEqual(a.workspace.layout.allTabs.first?.command, "codex resume \(Self.sid("x"))")
    }

    func testInboxDismissToastsMergeAndUndoRestoresAll() {
        let a = app("fixb7.undo")
        a.inboxDismissed("a")
        let first = a.toast?.id
        a.inboxDismissed("b")
        a.inboxDismissed("c")
        XCTAssertNotEqual(a.toast?.id, first)
        XCTAssertEqual(a.toasts.inboxUndo?.ids, ["a", "b", "c"])
        XCTAssertEqual(a.toast?.title, L.f("inbox.toast.dismissedN", 3))
        a.toast?.action?()
        XCTAssertNil(a.toasts.inboxUndo)
    }

    func testDismissAfterToastGoneStartsFresh() {
        let a = app("fixb7.fresh")
        a.inboxDismissed("a")
        a.dismissToast()
        a.inboxDismissed("b")
        XCTAssertEqual(a.toasts.inboxUndo?.ids, ["b"])
    }

    func testHistoryRevisionBumpsOnFeedChange() {
        let a = app("fixb7.rev")
        let before = a.history.revision
        load(a, [record("c", model: "claude-opus-4")])
        XCTAssertGreaterThan(a.history.revision, before)
    }
}
