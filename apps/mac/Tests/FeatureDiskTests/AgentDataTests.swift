import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureDisk

private let inPlace = json(#"{"places":[{"agent":"claude","root":"/h/.claude","exists":true,"linkTarget":null,"move":null},{"agent":"codex","root":"/h/.codex","exists":true,"linkTarget":null,"move":null}],"claudeApp":null,"busy":null,"recovered":[]}"#)
private let moved = json(#"{"places":[{"agent":"claude","root":"/h/.claude","exists":true,"linkTarget":"/d/.claude","move":{"target":"/d/.claude","backup":"/h/old","phase":"linked","originalDeleted":false}},{"agent":"codex","root":"/h/.codex","exists":true,"linkTarget":null,"move":{"target":"/d/.codex","backup":"/h/c","phase":"interrupted","originalDeleted":false}}],"busy":null,"recovered":[]}"#)

private func scan(_ bytes: Int) -> JSONValue {
    json(#"[{"agent":"claude","root":"/h/.claude","exists":true,"files":9,"bytes":99,"groups":[{"id":"debugLogs","kind":"cache","cleanable":true,"idleOnly":false,"files":2,"bytes":\#(bytes),"entries":[]},{"id":"transcripts","kind":"history","cleanable":false,"idleOnly":false,"files":5,"bytes":80,"entries":[]}]}]"#)
}

@MainActor
final class AgentDataTests: XCTestCase {
    private func until(_ check: () -> Bool) async {
        let end = Date().addingTimeInterval(5)
        while !check() && Date() < end { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(check())
    }

    private func replies(_ state: JSONValue = inPlace) -> [String: JSONValue] {
        ["ccm:agentdata-state": state, "ccm:agentdata-scan": scan(10), "ccm:agentdata-cancel": .bool(true), "ccm:agentdata-clean": json(#"{"ok":true,"files":2,"bytes":10,"skipped":1}"#)]
    }

    private func opened(_ fake: FakeChannels) async -> AgentDataModel {
        let m = AgentDataModel(hub: ChannelHub(channels: fake))
        await m.open()
        return m
    }

    func testNothingIsPickedAndOnlyCleanableGroupsCanBe() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        XCTAssertTrue(m.pickedGroups("claude").isEmpty)
        XCTAssertFalse(m.can(.clean, "claude"))
        await m.act(.clean, "claude")
        m.toggle("claude", "transcripts")
        XCTAssertTrue(m.pickedGroups("claude").isEmpty)
        XCTAssertEqual(fake.called("ccm:agentdata-clean"), 0)
    }

    func testCleanSendsThePickedGroupsAndReportsSkips() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        m.toggle("claude", "debugLogs")
        m.age = 7
        await m.act(.clean, "claude")
        XCTAssertEqual(sent(fake, "ccm:agentdata-clean"), [[.object(["agent": .string("claude"), "groups": .array([.string("debugLogs")]), "olderDays": .number(7)])]])
        XCTAssertEqual(m.notice, .warning(L.f("m7.agent.done.clean", "2", "10 B") + " " + L.f("m7.agent.skipped", "1")))
        XCTAssertTrue(m.pickedGroups("claude").isEmpty)
        XCTAssertEqual(fake.called("ccm:agentdata-scan"), 2)
    }

    func testDeclinedAndRunningKeepPicksAndListProcesses() async {
        let fake = FakeChannels(replies())
        fake.set("ccm:agentdata-clean", json(#"{"ok":false,"error":"cancelled"}"#))
        let m = await opened(fake)
        m.toggle("claude", "debugLogs")
        await m.act(.clean, "claude")
        XCTAssertEqual(m.notice, .info(L.s("m7.agent.err.cancelled")))
        XCTAssertEqual(m.pickedGroups("claude"), ["debugLogs"])
        fake.set("ccm:agentdata-clean", json(#"{"ok":false,"error":"running","procs":[{"pid":7,"name":"claude"},{"pid":8,"name":"node"}]}"#))
        await m.act(.clean, "claude")
        XCTAssertEqual(m.procs, ["claude (7)", "node (8)"])
        XCTAssertEqual(m.notice, .error(L.s("m7.agent.err.running")))
        XCTAssertEqual(fake.called("ccm:agentdata-scan"), 1)
    }

    func testChangedListDropsThePickAndSendsNothing() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        m.toggle("claude", "debugLogs")
        fake.set("ccm:agentdata-scan", scan(11))
        await m.refresh()
        XCTAssertEqual(m.notice, .listChanged)
        await m.act(.clean, "claude")
        XCTAssertEqual(fake.called("ccm:agentdata-clean"), 0)
    }

    func testFailedRescanRefusesToSend() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        m.toggle("claude", "debugLogs")
        fake.fail("ccm:agentdata-scan", .offline)
        await m.refresh()
        await m.act(.clean, "claude")
        XCTAssertEqual(m.notice, .listChanged)
        XCTAssertEqual(fake.called("ccm:agentdata-clean"), 0)
    }

    func testEachStateAllowsOnlyWhatCoreAccepts() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        for op in [AgentOp.undo, .delete, .discard] { await m.act(op, "claude") }
        await m.act(.strip, "codex")
        XCTAssertEqual(fake.calls.filter { !["ccm:agentdata-state", "ccm:agentdata-scan"].contains($0.0) }.count, 0)
        fake.set("ccm:agentdata-state", moved)
        await m.refresh()
        XCTAssertFalse(m.can(.move, "claude"))
        XCTAssertTrue(m.can(.undo, "claude"))
        XCTAssertTrue(m.can(.delete, "claude"))
        XCTAssertFalse(m.can(.clean, "claude"))
        XCTAssertTrue(m.can(.discard, "codex"))
        XCTAssertFalse(m.can(.delete, "codex"))
    }

    func testMoveFamilySendsOnlyTheAgent() async {
        for (op, channel, state) in [(AgentOp.move, "ccm:agentdata-move", inPlace), (.undo, "ccm:agentdata-undo", moved), (.delete, "ccm:agentdata-delete-original", moved)] {
            let fake = FakeChannels(replies(state))
            fake.set(channel, json(#"{"ok":false,"error":"locked"}"#))
            let m = await opened(fake)
            await m.act(op, "claude")
            XCTAssertEqual(sent(fake, channel), [[.object(["agent": .string("claude")])]])
            XCTAssertEqual(m.notice, .error(L.s("m7.agent.err.locked")))
        }
        let fake = FakeChannels(replies(moved))
        fake.set("ccm:agentdata-discard", json(#"{"ok":true}"#))
        fake.set("ccm:agentdata-strip", json(#"{"ok":false,"error":"nothing"}"#))
        let m = await opened(fake)
        await m.act(.discard, "codex")
        XCTAssertEqual(m.notice, .info(L.s("m7.agent.done.discard")))
        m.stripDays = 90
        await m.act(.strip, "claude")
        XCTAssertEqual(sent(fake, "ccm:agentdata-strip"), [[.object(["minDays": .number(90)])]])
    }

    func testCancelMidRunLocksOtherActionsAndSaysItStopped() async {
        let gate = GateChannels(replies(), hold: ["ccm:agentdata-clean"])
        let m = AgentDataModel(hub: ChannelHub(channels: gate))
        await m.open()
        m.toggle("claude", "debugLogs")
        let task = Task { await m.act(.clean, "claude") }
        await until { gate.pending == 1 }
        XCTAssertTrue(m.busy)
        await m.act(.move, "codex")
        await m.refresh()
        m.toggle("claude", "debugLogs")
        XCTAssertEqual(m.pickedGroups("claude"), ["debugLogs"])
        m.handle(ChannelEvent(name: "ccm:agentdata-event", payload: json(#"{"op":"scan","bytes":1,"files":1}"#)))
        XCTAssertNil(m.progress)
        m.handle(ChannelEvent(name: "ccm:agentdata-event", payload: json(#"{"op":"clean","bytes":5,"totalBytes":10,"files":1,"phase":"delete"}"#)))
        XCTAssertEqual(m.progress?.fraction, 0.5)
        await m.cancel()
        XCTAssertTrue(m.stopping)
        gate.release(0, json(#"{"ok":false,"error":"cancelled"}"#))
        await task.value
        XCTAssertNil(m.running)
        XCTAssertNil(m.progress)
        XCTAssertEqual(m.notice, .error(L.s("m7.agent.stopped.clean")))
        XCTAssertEqual(gate.fake.called("ccm:agentdata-move"), 0)
        XCTAssertEqual(gate.fake.called("ccm:agentdata-cancel"), 1)
    }

    func testBusyElsewhereLocksAndOlderStateReplyIsDropped() async {
        let gate = GateChannels(replies(), hold: ["ccm:agentdata-state"])
        let m = AgentDataModel(hub: ChannelHub(channels: gate))
        let first = Task { await m.load() }
        await until { gate.pending == 1 }
        let second = Task { await m.load() }
        await until { gate.pending == 2 }
        gate.release(1, json(#"{"places":[{"agent":"claude","root":"/n","exists":true}],"busy":"move","recovered":[]}"#))
        await second.value
        gate.release(0, inPlace)
        await first.value
        XCTAssertEqual(m.place("claude")?.root, "/n")
        XCTAssertTrue(m.busy)
        XCTAssertFalse(m.can(.move, "claude"))
    }

    func testEventsAndStringsExist() {
        for name in ["ccm:agentdata-event", "ccm:organize-changed"] { XCTAssertTrue(ChannelEventBridge.forwarded.contains(name)) }
        var keys = AgentText.groups.map { "m7.agent.group.\($0)" }
        keys += AgentText.kinds.map { "m7.agent.kind.\($0)" } + AgentText.phases.map { "m7.agent.phase.\($0)" } + AgentText.errors.map { "m7.agent.err.\($0)" }
        keys += OrgSpec.errors.map { "m7.org.err.\($0)" } + OrgSpec.kinds.map { "m7.org.kind.\($0)" } + OrgSpec.ruleKinds.map { "m7.org.rules.\($0)" }
        keys += OrgSection.allCases.map { "m7.org.section.\($0.rawValue)" } + ["claude", "codex", "claudeApp"].map { "m7.agent.name.\($0)" }
        keys += ["missing", "inPlace", "moved", "linked", "interrupted", "unfinished"].map { "m7.agent.standing.\($0)" }
        keys += ["clean", "strip", "delete", "discard"].map { "m7.agent.stopped.\($0)" }
        for key in keys {
            XCTAssertNotEqual(L.s(key), key)
        }
    }
}
