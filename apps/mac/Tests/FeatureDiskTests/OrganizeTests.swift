import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureDisk

private func orgState(mode: String = "type", auto: Bool = false, undone: Bool = false) -> JSONValue {
    json(#"{"settings":{"sources":["/dl"],"source":"/dl","mode":"\#(mode)","kinds":["image"],"rules":[],"auto":\#(auto)},"sources":[{"path":"/dl","label":"downloads","ok":true}],"runs":[{"id":"r1","at":1,"source":"/dl","moved":3,"bytes":30,"undone":\#(undone)}]}"#)
}

private let planReply = json(#"{"id":"p1","source":"/dl","items":[{"id":"0","name":"a","folder":"Images","target":"a","size":2},{"id":"1","name":"b","folder":"Docs","target":"b","size":3}],"skipped":[]}"#)
private let junkReply = json(#"{"indexed":true,"items":[{"path":"/e","state":"empty"},{"path":"/s","state":"broken"}]}"#)

@MainActor
final class OrganizeTests: XCTestCase {
    private func until(_ check: () -> Bool) async {
        let end = Date().addingTimeInterval(5)
        while !check() && Date() < end { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(check())
    }

    private func replies() -> [String: JSONValue] {
        [
            "ccm:organize-state": orgState(), "ccm:organize-plan": planReply, "ccm:organize-junk": junkReply, "ccm:organize-settings": orgState(auto: true),
            "ccm:organize-run": json(#"{"run":"r2","moved":1,"bytes":2,"failed":[{"name":"b","reason":"changed"}]}"#),
            "ccm:organize-undo": json(#"{"restored":2,"conflicts":[{"name":"c","reason":"occupied"}],"dirs":0}"#),
            "ccm:diskmap-delete": json(#"{"done":[{"path":"/e","size":0}],"failed":[{"path":"/s","reason":"EPERM"}],"freed":0}"#),
        ]
    }

    private func opened(_ fake: FakeChannels) async -> OrganizeModel {
        let m = OrganizeModel(hub: ChannelHub(channels: fake))
        await m.open()
        return m
    }

    func testRunNeedsOneConfirmAndSendsTheSeenPlan() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        await m.preview()
        m.toggleItem("1")
        m.askRun()
        XCTAssertEqual(fake.called("ccm:organize-run"), 0)
        m.cancelPending()
        await m.confirmPending()
        XCTAssertEqual(fake.called("ccm:organize-run"), 0)
        m.askRun()
        await m.confirmPending()
        XCTAssertEqual(sent(fake, "ccm:organize-run"), [[.object(["plan": .string("p1"), "exclude": .array([.string("1")])])]])
        XCTAssertEqual(m.issues, [OrgIssue(name: "b", reason: "changed")])
        XCTAssertEqual(m.notice, .warning(L.f("m7.org.ran", "1", "2 B", "1")))
        XCTAssertNil(m.plan.value)
    }

    func testRunIsRefusedWhenTheSelectionMovedUnderTheQuestion() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        await m.preview()
        m.askRun()
        m.toggleItem("0")
        await m.confirmPending()
        XCTAssertEqual(fake.called("ccm:organize-run"), 0)
        XCTAssertEqual(m.notice, .warning(L.s("m7.org.stale")))
    }

    func testSettingsChangeDropsThePlanAndItsQuestion() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        await m.preview()
        m.askRun()
        fake.set("ccm:organize-state", orgState(mode: "month"))
        await m.load()
        XCTAssertNil(m.plan.value)
        XCTAssertNil(m.pending)
    }

    func testLatePlanReplyIsDropped() async {
        let gate = GateChannels(replies(), hold: ["ccm:organize-plan"])
        let m = OrganizeModel(hub: ChannelHub(channels: gate))
        await m.open()
        let task = Task { await m.preview() }
        await until { gate.pending == 1 }
        gate.fake.set("ccm:organize-state", orgState(mode: "month"))
        await m.load()
        gate.release(0, planReply)
        await task.value
        XCTAssertNil(m.plan.value)
    }

    func testUndoAsksAndListsConflicts() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        m.askUndo("nope")
        XCTAssertNil(m.pending)
        m.askUndo("r1")
        XCTAssertEqual(fake.called("ccm:organize-undo"), 0)
        await m.confirmPending()
        XCTAssertEqual(sent(fake, "ccm:organize-undo"), [[.object(["run": .string("r1")])]])
        XCTAssertEqual(m.issues.map(\.name), ["c"])
    }

    func testUndoRefusedWhenAlreadyUndoneMeanwhile() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        m.askUndo("r1")
        fake.set("ccm:organize-state", orgState(undone: true))
        await m.load()
        await m.confirmPending()
        XCTAssertEqual(fake.called("ccm:organize-undo"), 0)
    }

    func testAutoOnAsksAndAutoOffDoesNot() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        await m.toggleAuto()
        XCTAssertEqual(fake.called("ccm:organize-settings"), 0)
        await m.confirmPending()
        XCTAssertEqual(sent(fake, "ccm:organize-settings"), [[.object(["auto": .bool(true)])]])
        await m.toggleAuto()
        XCTAssertNil(m.pending)
        XCTAssertEqual(sent(fake, "ccm:organize-settings").last, [.object(["auto": .bool(false)])])
    }

    func testJunkStartsUncheckedAndShowsEachFailure() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        await m.scanJunk()
        XCTAssertTrue(m.picks.isEmpty)
        await m.removeJunk()
        XCTAssertEqual(fake.called("ccm:diskmap-delete"), 0)
        m.toggleJunk("/e")
        m.toggleJunk("/s")
        await m.removeJunk()
        XCTAssertEqual(sent(fake, "ccm:diskmap-delete"), [DiskDTO.deleteArgs(paths: ["/e", "/s"], permanent: false)])
        XCTAssertEqual(m.junk.value?.items.map(\.path), ["/s"])
        XCTAssertEqual(m.outcome.result?.failed, [FailedItem(path: "/s", reason: "EPERM")])
    }

    func testJunkRescanClearsPicksAndDeclinedKeepsThem() async {
        let fake = FakeChannels(replies())
        let m = await opened(fake)
        await m.scanJunk()
        m.toggleJunk("/e")
        await m.scanJunk()
        await m.removeJunk()
        XCTAssertEqual(fake.called("ccm:diskmap-delete"), 0)
        fake.set("ccm:diskmap-delete", json(#"{"done":[],"failed":[],"freed":0,"cancelled":true}"#))
        m.toggleJunk("/e")
        await m.removeJunk()
        XCTAssertEqual(m.notice, .cancelled)
        XCTAssertEqual(m.junk.value?.items.count, 2)
        XCTAssertEqual(m.picks.count, 1)
    }

    func testRulesAndSources() async {
        let fake = FakeChannels(replies())
        fake.set("ccm:organize-add-source", .object(["state": orgState(), "reason": .string("system")]))
        let m = await opened(fake)
        m.addRule()
        XCTAssertFalse(m.rulesValid)
        await m.saveRules()
        XCTAssertEqual(fake.called("ccm:organize-settings"), 0)
        m.drafts[0] = OrgRule(kind: "ext", value: " pdf ", folder: " Docs ")
        await m.saveRules()
        XCTAssertEqual(sent(fake, "ccm:organize-settings"), [[.object(["rules": .array([.object(["kind": .string("ext"), "value": .string("pdf"), "folder": .string("Docs")])])])]])
        for bad in [("ext", "a b", "D"), ("size", "0", "D"), ("name", "a", "a/b"), ("name", "a", "con"), ("name", "a", "..")] {
            XCTAssertFalse(OrgSpec.valid(OrgRule(kind: bad.0, value: bad.1, folder: bad.2)))
        }
        await m.addSource("pick")
        XCTAssertEqual(m.notice, .error(L.f("m7.org.sourceBad", OrgSpec.errorText("system"))))
        await m.removeSource("/missing")
        XCTAssertEqual(fake.called("ccm:organize-remove-source"), 0)
    }

    func testChannelFailureIsShownWithRetry() async {
        let m = OrganizeModel(hub: ChannelHub(channels: FakeChannels()))
        await m.open()
        XCTAssertNotNil(m.state.error)
    }
}
