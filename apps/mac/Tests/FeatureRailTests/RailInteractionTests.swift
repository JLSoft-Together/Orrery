import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureRail

private func ref(_ id: String) -> SessionRef { SessionRef(machine: "local", id: id) }

final class RailSelectTests: XCTestCase {
    let order = ["a", "b", "c", "d", "e"].map(ref)

    func testToggleAddsAndRemoves() {
        var s = RailSelect()
        s.toggle(ref("b"))
        s.toggle(ref("d"))
        XCTAssertEqual(s.ordered(in: order), [ref("b"), ref("d")])
        s.toggle(ref("b"))
        XCTAssertEqual(s.ordered(in: order), [ref("d")])
        XCTAssertEqual(s.anchor, ref("b"))
    }

    func testRangeFromAnchorBothDirections() {
        var s = RailSelect()
        s.toggle(ref("b"))
        s.range(to: ref("d"), in: order)
        XCTAssertEqual(s.ordered(in: order), [ref("b"), ref("c"), ref("d")])
        s.range(to: ref("a"), in: order)
        XCTAssertEqual(s.ordered(in: order), [ref("a"), ref("b")])
    }

    func testRangeWithoutAnchorSelectsTarget() {
        var s = RailSelect()
        s.range(to: ref("c"), in: order)
        XCTAssertEqual(s.refs, [ref("c")])
        XCTAssertEqual(s.anchor, ref("c"))
    }

    func testPruneAndClear() {
        var s = RailSelect()
        s.toggle(ref("a"))
        s.toggle(ref("b"))
        s.prune(keeping: [ref("a")])
        XCTAssertEqual(s.refs, [ref("a")])
        XCTAssertNil(s.anchor)
        s.clear()
        XCTAssertTrue(s.isEmpty)
    }
}

final class RailWidthTests: XCTestCase {
    func testModes() {
        XCTAssertEqual(RailWidth.mode(for: 280), .full)
        XCTAssertEqual(RailWidth.mode(for: 200), .full)
        XCTAssertEqual(RailWidth.mode(for: 199), .compact)
        XCTAssertEqual(RailWidth.mode(for: 120), .compact)
        XCTAssertEqual(RailWidth.mode(for: 119), .icons)
    }

    func testClampAndSnap() {
        XCTAssertEqual(RailWidth.clamp(10), 56)
        XCTAssertEqual(RailWidth.clamp(900), 360)
        XCTAssertEqual(RailWidth.settle(87), 56)
        XCTAssertEqual(RailWidth.settle(88), 88)
        XCTAssertEqual(RailWidth.settle(500), 360)
    }

    @MainActor
    func testModelPersistsWidthAndResets() {
        let defaults = UserDefaults(suiteName: "rail-width-\(UUID().uuidString)")!
        let m = RailModel(defaults: defaults, gitFiles: nil)
        XCTAssertEqual(m.width, Dim.Rail.width)
        m.resize(by: -250)
        XCTAssertEqual(m.width, 56)
        XCTAssertEqual(m.mode, .icons)
        XCTAssertEqual(RailModel(defaults: defaults, gitFiles: nil).width, 56)
        m.resetWidth()
        XCTAssertEqual(m.width, Dim.Rail.width)
    }
}

final class RailPeekTests: XCTestCase {
    static let local = MachineInfo(id: MachineInfo.localId, name: "Local", link: .local, reach: .online)

    func inputs(_ configure: (inout MonitorSnapshot) -> Void) -> [RailMachineInput] {
        var snap = MonitorSnapshot(terminals: [
            TerminalSession(id: "t", title: "Fix rail", cwd: "/w/orrery", provider: .claude, status: .waiting, waitingFor: "permission", gitBranch: "main", lastActivityAt: "2026-12-15T10:00:00Z"),
        ], agents: [
            Agent(id: "m", terminalId: "t", role: .main, model: "claude-opus-4", status: .working),
            Agent(id: "s1", parentId: "m", terminalId: "t", role: .subagent, status: .working),
        ])
        snap.terminals[0].statusSince = "2026-12-15T10:00:00Z"
        configure(&snap)
        return [RailMachineInput(info: Self.local, state: MonitorState(snapshot: snap))]
    }

    func testMaskSecrets() {
        XCTAssertEqual(RailPeekBuilder.mask("use sk-abcdef123456 now"), "use ••• now")
        XCTAssertEqual(RailPeekBuilder.mask("token ghp_abcdefghij1234"), "token •••")
        XCTAssertEqual(RailPeekBuilder.mask("xoxb-1234567890-abc"), "•••")
        XCTAssertEqual(RailPeekBuilder.mask(String(repeating: "a1", count: 16)), "•••")
        XCTAssertEqual(RailPeekBuilder.mask("rm -rf build and sk-1"), "rm -rf build and sk-1")
        XCTAssertEqual(RailPeekBuilder.mask("/Users/jin/work/web/Orrery/apps/mac/Sources"), "/Users/jin/work/web/Orrery/apps/mac/Sources")
    }

    func testClipAt120() {
        let long = String(repeating: "x y ", count: 60)
        let clipped = RailPeekBuilder.clip(long)
        XCTAssertEqual(clipped.count, 121)
        XCTAssertTrue(clipped.hasSuffix("…"))
        XCTAssertEqual(RailPeekBuilder.clip("short"), "short")
    }

    func testQuestionMaskedAndClipped() {
        let q = "Allow sk-abcdef123456 " + String(repeating: "word ", count: 40)
        let ev = ActivityEvent(id: "e1", at: "2026-12-15T10:00:01Z", kind: "waiting", terminalId: "t", data: ActivityData(waitingFor: q))
        let peek = RailPeekBuilder.build(ref: ref("t"), inputs: inputs { $0.activity = [ev] }, now: Date())
        XCTAssertEqual(peek?.detail, "permission")
        XCTAssertTrue(peek?.question?.hasPrefix("Allow ••• ") == true)
        XCTAssertEqual(peek?.question?.count, 121)
    }

    func testLastFourLinesAndSubagents() {
        let events = (1...6).map {
            ActivityEvent(id: "e\($0)", at: "2026-12-15T10:00:0\($0)Z", kind: "tool", terminalId: "t", data: ActivityData(tool: "Tool\($0)"))
        } + [ActivityEvent(id: "x", at: "2026-12-15T10:00:09Z", kind: "tool", terminalId: "other", data: ActivityData(tool: "Other"))]
        let peek = RailPeekBuilder.build(ref: ref("t"), inputs: inputs { $0.activity = events }, now: Date())
        XCTAssertEqual(peek?.lines, ["Tool3", "Tool4", "Tool5", "Tool6"])
        XCTAssertEqual(peek?.subagents, 1)
        XCTAssertEqual(peek?.project, "orrery")
        XCTAssertEqual(peek?.branch, "main")
        XCTAssertEqual(peek?.model, Format.shortModel("claude-opus-4"))
    }

    func testSnoozeOnlyWhenSinceMatches() {
        let now = Date()
        let future = (now.timeIntervalSince1970 + 600) * 1000
        let match = inputs { $0.snoozes = ["t": SnoozeEntry(until: future, since: "2026-12-15T10:00:00Z")] }
        XCTAssertNotNil(RailPeekBuilder.build(ref: ref("t"), inputs: match, now: now)?.snoozedUntil)
        let stale = inputs { $0.snoozes = ["t": SnoozeEntry(until: future, since: "2026-12-14T10:00:00Z")] }
        XCTAssertNil(RailPeekBuilder.build(ref: ref("t"), inputs: stale, now: now)?.snoozedUntil)
    }

    func testMissingSessionReturnsNil() {
        XCTAssertNil(RailPeekBuilder.build(ref: ref("nope"), inputs: inputs { _ in }, now: Date()))
    }

    func testSnoozedAndNotedFlagsInTree() {
        let now = Date()
        let future = (now.timeIntervalSince1970 + 600) * 1000
        let ins = inputs {
            $0.snoozes = ["t": SnoozeEntry(until: future, since: "2026-12-15T10:00:00Z")]
            $0.terminals[0].note = "remember"
        }
        let tree = RailTree.build(ins, noBranch: "-", now: now)
        let s = tree.machines[0].projects[0].worktrees[0].sessions[0]
        XCTAssertTrue(s.snoozed)
        XCTAssertTrue(s.noted)
        let rows = RailFlatten.rows(tree, collapsed: [])
        let row = rows.first { $0.isSession }
        XCTAssertEqual(row?.snoozed, true)
        XCTAssertEqual(row?.noted, true)
    }
}

final class RailPinTests: XCTestCase {
    func tree() -> [RailMachineInput] {
        let snap = MonitorSnapshot(terminals: [
            TerminalSession(id: "a", title: "A", cwd: "/w/app", status: .idle, gitBranch: "main", lastActivityAt: "2026-12-15T10:00:03Z"),
            TerminalSession(id: "b", title: "B", cwd: "/w/app", status: .idle, gitBranch: "main", lastActivityAt: "2026-12-15T10:00:02Z"),
            TerminalSession(id: "c", title: "C", cwd: "/w/app", status: .idle, gitBranch: "main", lastActivityAt: "2026-12-15T10:00:01Z"),
            TerminalSession(id: "d", title: "D", cwd: "/w/app", status: .idle, gitBranch: "dev", lastActivityAt: "2026-12-15T10:00:00Z"),
        ], agents: [])
        return [RailMachineInput(info: RailPeekTests.local, state: MonitorState(snapshot: snap))]
    }

    func testPinOrderRespected() {
        let pins: Set<String> = ["local|a", "local|b", "local|c"]
        let t = RailTree.build(tree(), noBranch: "-", pins: pins, pinOrder: ["local|c", "local|a", "local|b"])
        let main = t.machines[0].projects[0].worktrees.first { $0.name == "main" }
        XCTAssertEqual(main?.sessions.map(\.id), ["c", "a", "b"])
    }

    func testDropAcceptance() {
        let pins: Set<String> = ["local|a", "local|b", "local|d"]
        let t = RailTree.build(tree(), noBranch: "-", pins: pins, pinOrder: Array(pins).sorted())
        let rows = RailFlatten.rows(t, collapsed: [])
        XCTAssertTrue(RailPinDrop.accepts(source: ref("a"), target: ref("b"), rows: rows))
        XCTAssertFalse(RailPinDrop.accepts(source: ref("a"), target: ref("d"), rows: rows))
        XCTAssertFalse(RailPinDrop.accepts(source: ref("a"), target: ref("c"), rows: rows))
        XCTAssertFalse(RailPinDrop.accepts(source: ref("a"), target: ref("a"), rows: rows))
        XCTAssertEqual(RailPinDrop.parse("mac-mini|abc"), SessionRef(machine: "mac-mini", id: "abc"))
        XCTAssertNil(RailPinDrop.parse("nobar"))
    }

    func testIconRows() {
        let t = RailTree.build(tree(), noBranch: "-")
        let rows = RailIcons.rows(t, collapsed: [])
        XCTAssertEqual(rows.count, 5)
        XCTAssertEqual(RailIcons.rows(t, collapsed: [rows[0].id]).count, 1)
    }
}

final class RailDropVerdictTests: XCTestCase {
    func testSameProjectUnpinnedMerges() {
        XCTAssertEqual(RailPinDrop.verdict(source: ref("a"), target: ref("b"), rows: [], sameProject: true), .merge)
    }

    func testOtherProjectIsRejected() {
        XCTAssertEqual(RailPinDrop.verdict(source: ref("a"), target: ref("b"), rows: [], sameProject: false), .reject)
    }

    func testSelfDropIsRejected() {
        XCTAssertEqual(RailPinDrop.verdict(source: ref("a"), target: ref("a"), rows: [], sameProject: true), .reject)
    }
}
