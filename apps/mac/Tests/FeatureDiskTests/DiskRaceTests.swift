import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureDisk

private let groupsA = json(#"{"groups":[{"size":10,"files":[{"path":"/old","mtime":1},{"path":"/new","mtime":9}]}],"wasted":10}"#)
private let groupsB = json(#"{"groups":[{"size":7,"files":[{"path":"/b1","mtime":1},{"path":"/b2","mtime":2}]}],"wasted":7}"#)
private let oldCancelled = json(#"{"ok":false,"cancelled":true,"groups":[]}"#)
private let started = json(#"{"started":true}"#)
private let apps = json(#"{"ok":true,"apps":[{"id":"/A.app","name":"A","size":50},{"id":"/B.app","name":"B","size":9}],"removed":[]}"#)
private let leftA = json(#"{"id":"/A.app","items":[{"path":"/p/a","size":10},{"path":"/p/b","size":20}]}"#)
private let leftB = json(#"{"id":"/B.app","items":[{"path":"/q","size":1}]}"#)
private let procsOne = json(#"{"ok":true,"procs":[{"pid":10,"start":"s1","name":"node","ramBytes":5},{"pid":12,"start":"s3","name":"java","ramBytes":7}]}"#)
private let procsTwo = json(#"{"ok":true,"procs":[{"pid":10,"start":"s1","name":"node","ramBytes":5,"lock":"system"}]}"#)

@MainActor
final class DiskRaceTests: XCTestCase {
    private func until(_ check: () -> Bool) async {
        let end = Date().addingTimeInterval(5)
        while !check() && Date() < end { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(check())
    }

    private func done(_ m: DupesModel, _ payload: JSONValue) {
        m.handle(ChannelEvent(name: "ccm:diskmap-dupes-done", payload: payload))
    }

    private func dupesFake() -> FakeChannels {
        FakeChannels(["ccm:diskmap-dupes": started, "ccm:diskmap-dupes-cancel": .bool(true), "ccm:diskmap-delete": json(#"{"done":[{"path":"/old","size":10}],"failed":[],"freed":10}"#)])
    }

    func testDupesOldDoneDoesNotEndTheNextRun() async {
        for old in [oldCancelled, groupsA] {
            let m = DupesModel(hub: ChannelHub(channels: dupesFake()))
            await m.start()
            await m.cancel()
            await m.start()
            done(m, old)
            XCTAssertTrue(m.running)
            XCTAssertTrue(m.groups.isEmpty)
            XCTAssertNil(m.notice)
            done(m, groupsB)
            XCTAssertFalse(m.running)
            XCTAssertEqual(m.groups.map(\.id), ["/b2"])
        }
    }

    func testDupesOldProgressIsIgnoredAndBusyRestartRecovers() async {
        let fake = dupesFake()
        let m = DupesModel(hub: ChannelHub(channels: fake))
        await m.start()
        await m.cancel()
        fake.set("ccm:diskmap-dupes", json(#"{"started":false,"error":"busy"}"#))
        await m.start()
        XCTAssertFalse(m.running)
        m.handle(ChannelEvent(name: "ccm:diskmap-dupes-progress", payload: json(#"{"stage":"hash","files":2,"filesDone":1}"#)))
        XCTAssertNil(m.progress)
        done(m, oldCancelled)
        fake.set("ccm:diskmap-dupes", started)
        await m.start()
        done(m, groupsB)
        XCTAssertEqual(m.groups.map(\.id), ["/b2"])
    }

    func testDupesCancelBeforeStartFailedExpectsNoOldEvent() async {
        let gate = GateChannels(["ccm:diskmap-dupes": started, "ccm:diskmap-dupes-cancel": .bool(true)], hold: ["ccm:diskmap-dupes"])
        let m = DupesModel(hub: ChannelHub(channels: gate))
        let first = Task { await m.start() }
        await until { gate.pending == 1 }
        await m.cancel()
        let second = Task { await m.start() }
        await until { gate.pending == 2 }
        gate.release(0, json(#"{"started":false,"error":"failed"}"#))
        await first.value
        gate.release(0, started)
        await second.value
        done(m, groupsB)
        XCTAssertEqual(m.groups.map(\.id), ["/b2"])
    }

    func testDupesRescanDropsSelectionBeforeSend() async {
        let fake = dupesFake()
        let m = DupesModel(hub: ChannelHub(channels: fake))
        await m.start()
        done(m, groupsA)
        m.toggle("/old")
        XCTAssertEqual(m.selection.count, 1)
        await m.start()
        done(m, groupsB)
        await m.delete()
        XCTAssertEqual(fake.called("ccm:diskmap-delete"), 0)
    }

    func testDupesLateDeleteReplyBlocksEverythingElse() async {
        let gate = GateChannels(["ccm:diskmap-dupes": started, "ccm:diskmap-delete": .null], hold: ["ccm:diskmap-delete"])
        let m = DupesModel(hub: ChannelHub(channels: gate))
        await m.start()
        done(m, groupsA)
        m.toggle("/old")
        let task = Task { await m.delete() }
        await until { gate.pending == 1 }
        await m.delete()
        await m.start()
        m.toggle("/old")
        done(m, groupsB)
        XCTAssertTrue(m.deleting)
        XCTAssertEqual(m.selection.ids, ["/old"])
        gate.release(0, json(#"{"done":[{"path":"/old","size":10}],"failed":[],"freed":10}"#))
        await task.value
        XCTAssertTrue(m.groups.isEmpty)
        XCTAssertEqual(gate.fake.called("ccm:diskmap-delete"), 1)
        XCTAssertEqual(gate.fake.called("ccm:diskmap-dupes"), 1)
    }

    func testLeftoversReopenedListDropsSelectionBeforeSend() async {
        let fake = FakeChannels(["ccm:diskapps-list": apps, "ccm:diskapps-leftovers": leftA])
        let m = AppsModel(hub: ChannelHub(channels: fake))
        await m.load()
        let a = m.list.value!.apps[0]
        await m.openLeftovers(a)
        m.toggle(m.leftovers.value!.items[0])
        fake.set("ccm:diskapps-leftovers", json(#"{"id":"/A.app","items":[{"path":"/p/a","size":99}]}"#))
        await m.openLeftovers(a)
        await m.delete(permanent: true)
        XCTAssertEqual(fake.called("ccm:diskapps-delete"), 0)
    }

    func testLeftoversOfTheFirstAppNeverReplaceTheSecond() async {
        let gate = GateChannels(["ccm:diskapps-list": apps, "ccm:diskapps-leftovers": leftA], hold: ["ccm:diskapps-leftovers"])
        let m = AppsModel(hub: ChannelHub(channels: gate))
        await m.load()
        let list = m.list.value!.apps
        let first = Task { await m.openLeftovers(list[0]) }
        await until { gate.pending == 1 }
        let second = Task { await m.openLeftovers(list[1]) }
        await until { gate.pending == 2 }
        gate.release(1, leftB)
        await second.value
        gate.release(0, leftA)
        await first.value
        XCTAssertEqual(m.leftovers.value?.id, "/B.app")
    }

    func testLeftoversLateDeleteReplyKeepsThePanel() async {
        let gate = GateChannels(["ccm:diskapps-list": apps, "ccm:diskapps-leftovers": leftA, "ccm:diskapps-delete": .null], hold: ["ccm:diskapps-delete"])
        let m = AppsModel(hub: ChannelHub(channels: gate))
        await m.load()
        let list = m.list.value!.apps
        await m.openLeftovers(list[0])
        m.toggle(m.leftovers.value!.items[0])
        let task = Task { await m.delete(permanent: false) }
        await until { gate.pending == 1 }
        await m.delete(permanent: false)
        m.closeLeftovers()
        await m.openLeftovers(list[1])
        m.toggle(m.leftovers.value!.items[1])
        XCTAssertEqual(m.selection.ids, ["/p/a"])
        XCTAssertEqual(m.leftovers.value?.id, "/A.app")
        gate.release(0, json(#"{"done":[{"path":"/p/a","size":10}],"failed":[],"freed":10}"#))
        await task.value
        XCTAssertEqual(m.leftovers.value?.items.map(\.path), ["/p/b"])
        XCTAssertEqual(gate.fake.called("ccm:diskapps-delete"), 1)
    }

    func testKillDropsRowsThatGotLockedOrLeft() async {
        let fake = FakeChannels(["ccm:diskram-snapshot": procsOne])
        let m = MemoryModel(hub: ChannelHub(channels: fake))
        await m.load()
        for r in m.procs.value! { m.toggle(r) }
        fake.set("ccm:diskram-snapshot", procsTwo)
        await m.load()
        await m.kill()
        XCTAssertTrue(m.picked.isEmpty)
        XCTAssertEqual(m.notice, .listChanged)
        XCTAssertEqual(fake.called("ccm:diskram-kill"), 0)
    }

    func testOlderSnapshotReplyIsDropped() async {
        let gate = GateChannels(["ccm:diskram-snapshot": procsOne], hold: ["ccm:diskram-snapshot"])
        let m = MemoryModel(hub: ChannelHub(channels: gate))
        let first = Task { await m.load() }
        await until { gate.pending == 1 }
        let second = Task { await m.load() }
        await until { gate.pending == 2 }
        gate.release(1, procsTwo)
        await second.value
        gate.release(0, procsOne)
        await first.value
        XCTAssertEqual(m.procs.value?.count, 1)
    }

    func testKillLateReplyRunsOnce() async {
        let gate = GateChannels(["ccm:diskram-snapshot": procsOne, "ccm:diskram-kill": .null], hold: ["ccm:diskram-kill"])
        let m = MemoryModel(hub: ChannelHub(channels: gate))
        await m.load()
        m.toggle(m.procs.value![0])
        let task = Task { await m.kill() }
        await until { gate.pending == 1 }
        await m.kill()
        m.toggle(m.procs.value![1])
        XCTAssertEqual(m.picked.count, 1)
        gate.release(0, json(#"{"ok":true,"killed":1}"#))
        await task.value
        XCTAssertEqual(gate.fake.called("ccm:diskram-kill"), 1)
        XCTAssertTrue(m.picked.isEmpty)
    }
}
