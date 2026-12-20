import XCTest
import OrreryBridge
import FeatureWorkspace
@testable import Router

@MainActor
final class McpWiringTests: XCTestCase {
    private let uuid = "0f8fad5b-d9cb-469f-a165-70867728950e"

    private func tab(_ ref: SessionRef) -> PaneTab {
        PaneTab(id: "t1", source: .session(ref), title: "a", cwd: "/w")
    }

    func testReopenResumesTheLocalAgentSession() {
        let open = McpWiring.reopen(tab: tab(SessionRef(id: uuid)), provider: .claude)
        XCTAssertEqual(open, .agentResume(preset: "claude", cwd: "/w", model: nil, resume: uuid))
    }

    func testCodexResumeUsesTheThreadIdWithoutTheMonitorPrefix() {
        let expected = HubOpen.agentResume(preset: "codex", cwd: "/w", model: nil, resume: uuid)
        XCTAssertEqual(McpWiring.reopen(tab: tab(SessionRef(id: "codex:\(uuid)")), provider: .codex), expected)
        XCTAssertEqual(McpWiring.reopen(tab: tab(SessionRef(id: uuid)), provider: .codex), expected)
        XCTAssertEqual(McpWiring.resumeId(SessionRef(id: "codex:\(uuid)"), provider: .codex), uuid)
    }

    func testReopenRefusesIdsThatCoreWouldDropAndStartFresh() {
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(id: "s1")), provider: .claude))
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(id: "codex:s1")), provider: .codex))
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(id: "codex:\(uuid)")), provider: .claude))
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(id: "\(uuid)x")), provider: .claude))
    }

    func testReopenRefusesShellDeepseekRemoteAndPlainTabs() {
        let id = SessionRef(id: uuid)
        XCTAssertNil(McpWiring.reopen(tab: tab(id), provider: .shell))
        XCTAssertNil(McpWiring.reopen(tab: tab(id), provider: .deepseek))
        XCTAssertNil(McpWiring.reopen(tab: tab(id), provider: nil))
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(machine: "other", id: uuid)), provider: .claude))
        XCTAssertNil(McpWiring.reopen(tab: PaneTab(id: "t2", source: .shell, title: "sh", cwd: "/w"), provider: .claude))
    }

    func testWatchTracksMissingAndRestartClearsIt() {
        let w = McpWatch()
        w.apply(["a", "b"])
        XCTAssertEqual(w.missing, ["a", "b"])
        XCTAssertEqual(w.generation(of: "a"), 0)
        w.restarted("a")
        XCTAssertEqual(w.missing, ["b"])
        XCTAssertEqual(w.generation(of: "a"), 1)
        w.restarted("a")
        XCTAssertEqual(w.generation(of: "a"), 2)
        XCTAssertEqual(w.generation(of: "b"), 0)
    }

    func testStaleProbeResultNeverOverwritesANewerOne() {
        let w = McpWatch()
        let old = w.begin()
        let new = w.begin()
        w.commit(["b"], ticket: new)
        w.commit(["a"], ticket: old)
        XCTAssertEqual(w.missing, ["b"])
    }

    func testRestartInvalidatesProbeThatWasInFlight() {
        let w = McpWatch()
        let ticket = w.begin()
        w.restarted("a")
        XCTAssertFalse(w.commit(["a"], ticket: ticket))
        XCTAssertTrue(w.missing.isEmpty)
        XCTAssertTrue(w.commit(["b"], ticket: w.begin()))
        XCTAssertEqual(w.missing, ["b"])
    }

    func testPruneDropsGenerationsGraceTasksAndMissingOfClosedTabs() {
        let w = McpWatch()
        w.restarted("gone")
        w.restarted("kept")
        w.apply(["gone", "kept"])
        let task = Task<Void, Never> { try? await Task.sleep(for: .seconds(30)) }
        w.graces["gone"] = task
        w.prune(alive: ["kept"])
        XCTAssertEqual(w.generation(of: "gone"), 0)
        XCTAssertEqual(w.generation(of: "kept"), 1)
        XCTAssertEqual(w.missing, ["kept"])
        XCTAssertTrue(w.graces.isEmpty)
        XCTAssertTrue(task.isCancelled)
    }

    func testCancelAllStopsGraceAndTrailingTasks() {
        let w = McpWatch()
        let grace = Task<Void, Never> { try? await Task.sleep(for: .seconds(30)) }
        let trailing = Task<Void, Never> { try? await Task.sleep(for: .seconds(30)) }
        w.graces["a"] = grace
        w.trailing = trailing
        w.cancelAll()
        XCTAssertTrue(grace.isCancelled && trailing.isCancelled)
        XCTAssertNil(w.trailing)
    }
}
