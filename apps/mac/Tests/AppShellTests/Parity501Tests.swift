import XCTest
import OrreryBridge
import OrreryUI
@testable import Router
@testable import AppShell

final class Parity501Tests: XCTestCase {
    func testAgentIsFoundUnderItsShellOnly() {
        let up = [30: 20, 20: 10, 10: 1, 50: 1]
        XCTAssertTrue(PaneAgent.inside(shell: 10, agents: [50, 30], parent: { up[$0] }))
        XCTAssertFalse(PaneAgent.inside(shell: 10, agents: [50], parent: { up[$0] }))
        XCTAssertFalse(PaneAgent.inside(shell: 0, agents: [30], parent: { up[$0] }))
        XCTAssertFalse(PaneAgent.inside(shell: 10, agents: [7], parent: { $0 == 7 ? 8 : 7 }))
    }

    func testWheelZoomAddsUpTrackpadMovesAndTakesOneStepPerNotch() {
        var w = WheelZoomSteps()
        XCTAssertNil(w.feed(40, precise: true))
        XCTAssertEqual(w.feed(30, precise: true), .zoomIn)
        XCTAssertEqual(w.rest, 0)
        XCTAssertEqual(w.feed(-1, precise: false), .zoomOut)
        XCTAssertNil(w.feed(0, precise: false))
        XCTAssertTrue(WheelZoomSteps.applies(.control))
        XCTAssertFalse(WheelZoomSteps.applies([.control, .option]))
        XCTAssertFalse(WheelZoomSteps.applies([]))
    }

    @MainActor
    func testCommandPlusZoomsInWithAndWithoutShift() {
        for mods in [Mods.command, [.command, .shift]] {
            XCTAssertEqual(KeyRouter.decide(Shortcut("+", mods), keyCode: 24, ctx: KeyContext(), menuChords: []), .command(.zoomIn))
        }
    }

    func testIdleChatTargetNeedsAnIdleSession() {
        var t = TerminalSession(id: "t1", title: "a", cwd: "/a", provider: .claude, status: .idle, waitingFor: nil, gitBranch: nil, lastActivityAt: nil)
        XCTAssertNil(ChatTarget.idle(t, paneKey: "p"))
        t.statusSince = "2026-12-24T01:00:00Z"
        XCTAssertEqual(ChatTarget.idle(t, paneKey: "p"), ChatTarget(paneKey: "p", itemId: "idle:t1", stamp: "idle|2026-12-24T01:00:00Z"))
        t.status = .working
        XCTAssertNil(ChatTarget.idle(t, paneKey: "p"))
    }
}
