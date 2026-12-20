import XCTest
import OrreryBridge
import FeatureWorkspace
@testable import Router

@MainActor
final class McpWiringTests: XCTestCase {
    private func tab(_ ref: SessionRef) -> PaneTab {
        PaneTab(id: "t1", source: .session(ref), title: "a", cwd: "/w")
    }

    func testReopenResumesTheLocalAgentSession() {
        let open = McpWiring.reopen(tab: tab(SessionRef(id: "s1")), provider: .claude)
        XCTAssertEqual(open, .agentResume(preset: "claude", cwd: "/w", model: nil, resume: "s1"))
        XCTAssertEqual(McpWiring.reopen(tab: tab(SessionRef(id: "s2")), provider: .codex), .agentResume(preset: "codex", cwd: "/w", model: nil, resume: "s2"))
    }

    func testReopenRefusesShellDeepseekRemoteAndPlainTabs() {
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(id: "s1")), provider: .shell))
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(id: "s1")), provider: .deepseek))
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(id: "s1")), provider: nil))
        XCTAssertNil(McpWiring.reopen(tab: tab(SessionRef(machine: "other", id: "s1")), provider: .claude))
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
}
