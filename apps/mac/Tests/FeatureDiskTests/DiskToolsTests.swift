import XCTest
import OrreryBridge
import OrreryUI
@testable import FeatureDisk

private final class GateChannels: Channels, @unchecked Sendable {
    let fake: FakeChannels
    private let lock = NSLock()
    private var held: Set<String>
    private var waiting: [CheckedContinuation<Result<JSONValue, ChannelError>, Never>] = []

    init(_ replies: [String: JSONValue], hold: Set<String>) {
        fake = FakeChannels(replies)
        held = hold
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        let reply = await fake.call(channel, args)
        guard lock.withLock({ held.contains(channel) }) else { return reply }
        return await withCheckedContinuation { c in lock.withLock { waiting.append(c) } }
    }

    var pending: Int { lock.withLock { waiting.count } }

    func release(_ index: Int, _ reply: JSONValue) {
        let c = lock.withLock { waiting.remove(at: index) }
        c.resume(returning: .success(reply))
    }
}

private func json(_ text: String) -> JSONValue {
    try! JSONDecoder().decode(JSONValue.self, from: Data(text.utf8))
}

private func sent(_ fake: FakeChannels, _ channel: String) -> [[JSONValue]] {
    fake.calls.filter { $0.0 == channel }.map(\.1)
}

private let partial = json(#"{"done":[{"path":"/p/a","size":10}],"failed":[{"path":"/p/b","reason":"locked:open"}],"freed":10,"permanent":false}"#)
private let declined = json(#"{"done":[],"failed":[],"freed":0,"permanent":false,"cancelled":true}"#)

private let cleanReplies: [String: JSONValue] = [
    "ccm:diskclean-categories": json(#"[{"id":"node_modules","group":"dev","preselect":true},{"id":"cache","group":"dev","preselect":false}]"#),
    "ccm:diskclean-scan": json(#"{"items":[{"path":"/p/a","size":10,"category":"node_modules"},{"path":"/p/b","size":20,"category":"node_modules"},{"path":"/p/c","size":1,"category":"node_modules","locked":"run"},{"path":"bin","size":3,"category":"bin","action":"bin"}]}"#),
    "ccm:diskclean-cancel": .bool(true),
    "ccm:diskclean-delete": partial,
    "ccm:diskclean-empty-bin": json(#"{"done":true,"freed":3}"#),
]

private let appList = json(#"{"ok":true,"apps":[{"id":"/Applications/A.app","name":"A","size":50,"blocked":null},{"id":"/Applications/S.app","name":"S","size":9,"blocked":"system"}],"removed":[]}"#)
private let leftovers = json(#"{"id":"/Applications/A.app","installed":true,"items":[{"path":"/p/a","size":10,"match":"exact"},{"path":"/p/b","size":20,"match":"loose"}]}"#)
private let dupesDone = json(#"{"groups":[{"size":10,"files":[{"path":"/old","mtime":1},{"path":"/new","mtime":9}]},{"size":100,"files":[{"path":"/x","mtime":1},{"path":"/y","mtime":2},{"path":"/z","mtime":3}]},{"size":5,"files":[{"path":"/solo","mtime":1}]}],"wasted":210}"#)
private let procs = json(#"{"ok":true,"procs":[{"pid":10,"start":"s1","name":"node","ramBytes":5},{"pid":11,"start":"s2","name":"orrery","ramBytes":9,"lock":"self"},{"pid":12,"start":"s3","name":"java","ramBytes":7}]}"#)
private let moveList = json(#"[{"id":"c1","path":"/big","kind":"gradle","size":9},{"id":"c2","path":"/dock","kind":"docker","guide":true}]"#)
private let moveState = json(#"{"moves":[{"id":"m1","source":"/a","target":"/Volumes/x/a","bytes":4,"state":"moved"}],"pending":[{"id":"p1","kind":"move","stage":"linked","source":"/s","target":"/t"}],"running":null}"#)
private let volumes = json(#"[{"mount":"/Volumes/x","label":"X","free":100,"total":200,"ok":true},{"mount":"/","label":"Main","free":1,"total":2,"ok":false,"reason":"same"}]"#)
private let plan = json(#"{"plan":{"id":"pl1","candidate":"c1","source":"/big","target":"/Volumes/x/OrreryMoved/big","bytes":9,"need":10,"free":100}}"#)

@MainActor
final class DiskToolsTests: XCTestCase {
    private func until(_ check: () -> Bool) async {
        let end = Date().addingTimeInterval(5)
        while !check() && Date() < end { try? await Task.sleep(for: .milliseconds(5)) }
        XCTAssertTrue(check())
    }

    private func hub(_ channels: any Channels) -> ChannelHub { ChannelHub(channels: channels) }

    private func scanned(_ fake: FakeChannels) async -> CleanModel {
        let m = CleanModel(hub: hub(fake))
        await m.load()
        await m.scan(root: "/p")
        return m
    }

    func testCleanPreselectsCategoriesButNeverResults() async {
        let fake = FakeChannels(cleanReplies)
        let m = CleanModel(hub: hub(fake))
        m.openPaths = { ["/open"] }
        await m.load()
        XCTAssertEqual(m.chosen, ["node_modules"])
        await m.scan(root: "/p")
        XCTAssertEqual(sent(fake, "ccm:diskclean-scan"), [[.object(["ids": .array([.string("node_modules")]), "roots": .array([.string("/p")]), "open": .array([.string("/open")])])]])
        XCTAssertEqual(m.items.count, 4)
        XCTAssertTrue(m.selection.isEmpty)
        await m.delete(permanent: false)
        XCTAssertEqual(fake.called("ccm:diskclean-delete"), 0)
    }

    func testCleanNeverScansVolumeRootOrHome() {
        XCTAssertNil(CleanModel.scanRoot("/", home: "/Users/demo"))
        XCTAssertNil(CleanModel.scanRoot("/Users/demo", home: "/Users/demo"))
        XCTAssertEqual(CleanModel.scanRoot("/Users/demo/work", home: "/Users/demo"), "/Users/demo/work")
    }

    func testCleanDeleteSendsSeenSelectionAndKeepsFailures() async {
        let fake = FakeChannels(cleanReplies)
        let m = await scanned(fake)
        for i in m.items { m.toggle(i) }
        XCTAssertEqual(m.selection.ids, ["/p/a", "/p/b"])
        XCTAssertEqual(m.selection.bytes, 30)
        await m.delete(permanent: false)
        XCTAssertEqual(sent(fake, "ccm:diskclean-delete"), [[.object(["paths": .array([.string("/p/a"), .string("/p/b")]), "open": .array([])])]])
        XCTAssertEqual(m.outcome.result?.failed, [FailedItem(path: "/p/b", reason: "locked:open")])
        XCTAssertFalse(m.items.contains { $0.path == "/p/a" })
        XCTAssertEqual(m.selection.ids, ["/p/b"])
    }

    func testCleanDeclinedConfirmKeepsEverything() async {
        let fake = FakeChannels(cleanReplies)
        fake.set("ccm:diskclean-delete", declined)
        let m = await scanned(fake)
        m.toggle(m.items.first { $0.path == "/p/a" }!)
        await m.delete(permanent: true)
        XCTAssertEqual(m.notice, .cancelled)
        XCTAssertEqual(m.items.count, 4)
        XCTAssertNil(m.outcome.result)
    }

    func testCleanLateScanReplyAfterCancelIsMarkedCancelled() async {
        let gate = GateChannels(cleanReplies, hold: ["ccm:diskclean-scan"])
        let m = CleanModel(hub: hub(gate))
        await m.load()
        let task = Task { await m.scan(root: nil) }
        await until { gate.pending == 1 }
        m.handle(ChannelEvent(name: "ccm:diskclean-progress", payload: json(#"{"category":"node_modules","count":2,"bytes":9}"#)))
        XCTAssertNotNil(m.progress)
        await m.cancel()
        gate.release(0, json(#"{"items":[]}"#))
        await task.value
        XCTAssertFalse(m.scanning)
        XCTAssertNil(m.progress)
        XCTAssertEqual(m.notice, .cancelled)
        XCTAssertEqual(gate.fake.called("ccm:diskclean-cancel"), 1)
    }

    func testCleanBinUsesItsOwnChannel() async {
        let fake = FakeChannels(cleanReplies)
        let m = await scanned(fake)
        await m.special(m.items.first { $0.action == "bin" }!)
        XCTAssertEqual(fake.called("ccm:diskclean-empty-bin"), 1)
        XCTAssertEqual(fake.called("ccm:diskclean-delete"), 0)
        XCTAssertFalse(m.items.contains { $0.action == "bin" })
    }

    private func found(_ fake: FakeChannels) async -> DupesModel {
        let m = DupesModel(hub: hub(fake))
        await m.start()
        m.handle(ChannelEvent(name: "ccm:diskmap-dupes-done", payload: dupesDone))
        return m
    }

    func testDupesKeepNewestAndDeleteOnlyPicked() async {
        let fake = FakeChannels(["ccm:diskmap-dupes": json(#"{"started":true}"#), "ccm:diskmap-delete": json(#"{"done":[{"path":"/y","size":100}],"failed":[{"path":"/x","reason":"changed"}],"freed":100}"#)])
        let m = await found(fake)
        XCTAssertEqual(m.groups.map(\.id), ["/z", "/new"])
        XCTAssertTrue(m.selection.isEmpty)
        m.toggle("/z")
        XCTAssertTrue(m.selection.isEmpty)
        m.toggle("/y")
        m.toggle("/x")
        await m.delete()
        XCTAssertEqual(sent(fake, "ccm:diskmap-delete"), [DiskDTO.deleteArgs(paths: ["/x", "/y"], permanent: false)])
        XCTAssertEqual(m.groups.first?.files.map(\.path), ["/z", "/x"])
        XCTAssertEqual(m.outcome.result?.failed.map(\.reason), ["changed"])
    }

    func testDupesCancelIgnoresLateEventsAndReply() async {
        let gate = GateChannels(["ccm:diskmap-dupes": json(#"{"started":true}"#), "ccm:diskmap-dupes-cancel": .bool(true)], hold: ["ccm:diskmap-dupes"])
        let m = DupesModel(hub: hub(gate))
        let task = Task { await m.start() }
        await until { gate.pending == 1 }
        await m.cancel()
        gate.release(0, json(#"{"started":false,"error":"busy"}"#))
        await task.value
        m.handle(ChannelEvent(name: "ccm:diskmap-dupes-done", payload: dupesDone))
        XCTAssertTrue(m.groups.isEmpty)
        XCTAssertFalse(m.running)
        XCTAssertEqual(m.notice, .cancelled)
    }

    func testDupesNotIndexedIsReported() async {
        let m = DupesModel(hub: hub(FakeChannels(["ccm:diskmap-dupes": json(#"{"started":false,"error":"not-indexed"}"#)])))
        await m.start()
        XCTAssertFalse(m.running)
        XCTAssertEqual(m.notice, .warning(L.s("m6.dupes.notIndexed")))
    }

    private func appsModel(_ fake: FakeChannels) async -> (AppsModel, InstalledApp, InstalledApp) {
        let m = AppsModel(hub: hub(fake))
        await m.load()
        let apps = m.list.value!.apps
        return (m, apps[0], apps[1])
    }

    func testUninstallSendsIdOnceAndBlockedAppSendsNothing() async {
        let fake = FakeChannels(["ccm:diskapps-list": appList, "ccm:diskapps-uninstall": json(#"{"ok":true,"mode":"trashed"}"#)])
        let (m, a, s) = await appsModel(fake)
        await m.uninstall(s)
        XCTAssertEqual(fake.called("ccm:diskapps-uninstall"), 0)
        await m.uninstall(a)
        XCTAssertEqual(sent(fake, "ccm:diskapps-uninstall"), [[.object(["id": .string(a.id)])]])
        XCTAssertEqual(fake.called("ccm:diskapps-list"), 2)
    }

    func testUninstallErrorCancelAndStaleRow() async {
        let fake = FakeChannels(["ccm:diskapps-list": appList, "ccm:diskapps-uninstall": json(#"{"ok":false,"error":"cancelled"}"#)])
        let (m, a, _) = await appsModel(fake)
        await m.uninstall(a)
        XCTAssertEqual(m.notice, .cancelled)
        fake.set("ccm:diskapps-uninstall", json(#"{"ok":false,"error":"failed"}"#))
        await m.uninstall(a)
        XCTAssertEqual(m.notice, .code("failed"))
        var old = a
        old.size = 1
        await m.uninstall(old)
        XCTAssertEqual(m.notice, .listChanged)
        XCTAssertEqual(fake.called("ccm:diskapps-uninstall"), 2)
    }

    func testLeftoversDeletePartialAndDeclined() async {
        let fake = FakeChannels(["ccm:diskapps-list": appList, "ccm:diskapps-leftovers": leftovers, "ccm:diskapps-delete": declined])
        let (m, a, _) = await appsModel(fake)
        await m.openLeftovers(a)
        XCTAssertTrue(m.selection.isEmpty)
        await m.delete(permanent: false)
        XCTAssertEqual(fake.called("ccm:diskapps-delete"), 0)
        for i in m.leftovers.value!.items { m.toggle(i) }
        await m.delete(permanent: false)
        XCTAssertEqual(m.notice, .cancelled)
        XCTAssertEqual(m.leftovers.value?.items.count, 2)
        fake.set("ccm:diskapps-delete", partial)
        await m.delete(permanent: true)
        XCTAssertEqual(sent(fake, "ccm:diskapps-delete").last, [.object(["id": .string(a.id), "paths": .array([.string("/p/a"), .string("/p/b")]), "permanent": .bool(true)])])
        XCTAssertEqual(m.leftovers.value?.items.map(\.path), ["/p/b"])
        XCTAssertEqual(m.outcome.result?.failed.count, 1)
    }

    func testLateLeftoversReplyIsDropped() async {
        let gate = GateChannels(["ccm:diskapps-list": appList, "ccm:diskapps-leftovers": leftovers], hold: ["ccm:diskapps-leftovers"])
        let m = AppsModel(hub: hub(gate))
        await m.load()
        let a = m.list.value!.apps[0]
        let task = Task { await m.openLeftovers(a) }
        await until { gate.pending == 1 }
        m.closeLeftovers()
        gate.release(0, leftovers)
        await task.value
        XCTAssertNil(m.leftovers.value)
    }

    func testSnapshotsScheduleCompareAndLateReply() async {
        let list = json(#"[{"id":"a","at":1,"bytes":5,"roots":["/"]},{"id":"b","at":9,"bytes":6,"roots":["/"]}]"#)
        let schedule = json(#"{"freq":"daily","telegram":false,"last":{"at":5,"ok":false},"running":false,"paused":false}"#)
        let gate = GateChannels(["ccm:diskmap-snap-list": list, "ccm:diskmap-schedule-get": schedule, "ccm:diskmap-schedule-set": json(#"{"freq":"weekly","telegram":false}"#), "ccm:diskmap-snap-compare": .null], hold: ["ccm:diskmap-snap-compare"])
        let m = SnapModel(hub: hub(gate))
        await m.load()
        XCTAssertEqual(m.snaps.value?.map(\.id), ["b", "a"])
        XCTAssertEqual(m.schedule.value?.lastOk, false)
        await m.setFrequency("weekly")
        XCTAssertEqual(m.schedule.value?.freq, "weekly")
        let first = Task { await m.open("a") }
        await until { gate.pending == 1 }
        let second = Task { await m.open("b") }
        await until { gate.pending == 2 }
        gate.release(1, json(#"{"path":"","covered":true,"rows":[{"path":"/r","delta":3,"before":1,"after":4,"state":"changed"}],"top":[]}"#))
        await second.value
        gate.release(0, .null)
        await first.value
        XCTAssertEqual(m.compare.value?.id, "b")
        XCTAssertEqual(m.compare.value?.rows.first?.delta, 3)
        XCTAssertNil(m.notice)
    }

    func testSnapshotFailures() async {
        let fake = FakeChannels(["ccm:diskmap-snap-compare": .null])
        let m = SnapModel(hub: hub(fake))
        await m.load()
        XCTAssertNotNil(m.snaps.error)
        await m.open("a")
        XCTAssertEqual(m.notice, .warning(L.s("m6.snap.noCompare")))
        await m.setFrequency("off")
        XCTAssertEqual(fake.called("ccm:diskmap-schedule-set"), 0)
    }

    private func moveFake() -> FakeChannels {
        FakeChannels(["ccm:diskmove-list": moveList, "ccm:diskmove-state": moveState, "ccm:diskmove-volumes": volumes, "ccm:diskmove-plan": plan, "ccm:diskmove-run": json(#"{"ok":true,"leftover":"/big.orrery-moving"}"#)])
    }

    private func planned(_ m: MoveModel) async {
        await m.load()
        await m.choose(m.candidates.value![0])
        await m.makePlan(m.volumes.value![0])
    }

    func testMoveNeedsPlanAndRefusesGuideAndBadVolume() async {
        let fake = moveFake()
        let m = MoveModel(hub: hub(fake))
        await m.load()
        await m.run()
        await m.choose(m.candidates.value![1])
        XCTAssertEqual(fake.called("ccm:diskmove-volumes"), 0)
        await m.choose(m.candidates.value![0])
        await m.makePlan(m.volumes.value![1])
        XCTAssertEqual(fake.called("ccm:diskmove-plan"), 0)
        XCTAssertEqual(fake.called("ccm:diskmove-run"), 0)
        await m.makePlan(m.volumes.value![0])
        await m.run()
        XCTAssertEqual(sent(fake, "ccm:diskmove-run"), [[.object(["plan": .string("pl1")])]])
        XCTAssertEqual(m.notice, .warning(L.s("m6.move.moved") + " " + L.f("m6.move.leftover", "/big.orrery-moving")))
    }

    func testMovePlanDroppedWhenCandidateListChanged() async {
        let fake = moveFake()
        let m = MoveModel(hub: hub(fake))
        await planned(m)
        fake.set("ccm:diskmove-list", json(#"[{"id":"c1","path":"/big","block":"link"}]"#))
        await m.load()
        await m.run()
        XCTAssertEqual(fake.called("ccm:diskmove-run"), 0)
        XCTAssertEqual(m.notice, .listChanged)
    }

    func testMoveFailureCancelledBackAndRecover() async {
        let fake = moveFake()
        fake.set("ccm:diskmove-run", json(#"{"ok":false,"error":"locked","holder":"java"}"#))
        fake.set("ccm:diskmove-back", json(#"{"ok":false,"cancelled":true}"#))
        fake.set("ccm:diskmove-recover", json(#"{"ok":true}"#))
        let m = MoveModel(hub: hub(fake))
        await planned(m)
        await m.run()
        XCTAssertEqual(m.notice, .error(L.f("m6.failed", DiskReason.text("locked")) + " " + L.f("m6.move.holder", "java")))
        await m.back(m.state.value!.moves[0])
        XCTAssertEqual(m.notice, .cancelled)
        XCTAssertEqual(sent(fake, "ccm:diskmove-back"), [[.object(["move": .string("m1")])]])
        let p = m.state.value!.pending[0]
        XCTAssertEqual(p.actions, ["finish", "restore"])
        await m.recover(p, action: "other")
        XCTAssertEqual(fake.called("ccm:diskmove-recover"), 0)
        await m.recover(p, action: "restore")
        XCTAssertEqual(sent(fake, "ccm:diskmove-recover"), [[.object(["pending": .string("p1"), "action": .string("restore")])]])
    }

    func testMoveCancelMidRunSendsRunOnce() async {
        let gate = GateChannels(["ccm:diskmove-list": moveList, "ccm:diskmove-state": moveState, "ccm:diskmove-volumes": volumes, "ccm:diskmove-plan": plan, "ccm:diskmove-cancel": .bool(true), "ccm:diskmove-run": .null], hold: ["ccm:diskmove-run"])
        let m = MoveModel(hub: hub(gate))
        await planned(m)
        let task = Task { await m.run() }
        await until { gate.pending == 1 }
        m.handle(ChannelEvent(name: "ccm:diskmove-progress", payload: json(#"{"phase":"copy","bytes":1,"total":9}"#)))
        XCTAssertEqual(m.progress?.total, 9)
        await m.run()
        await m.cancel()
        gate.release(0, json(#"{"ok":false,"error":"cancelled","cancelled":true,"rolledBack":true}"#))
        await task.value
        XCTAssertFalse(m.running)
        XCTAssertEqual(m.notice, .cancelled)
        XCTAssertEqual(gate.fake.called("ccm:diskmove-run"), 1)
        XCTAssertEqual(gate.fake.called("ccm:diskmove-cancel"), 1)
    }

    private func memory(_ fake: FakeChannels) async -> MemoryModel {
        let m = MemoryModel(hub: hub(fake))
        await m.load()
        return m
    }

    func testKillSendsOnlyPickedUnlockedWithStart() async {
        let fake = FakeChannels(["ccm:diskram-snapshot": procs, "ccm:diskram-kill": json(#"{"ok":true,"killed":1}"#)])
        let m = await memory(fake)
        XCTAssertTrue(m.picked.isEmpty)
        await m.kill()
        XCTAssertEqual(fake.called("ccm:diskram-kill"), 0)
        for r in m.procs.value! { m.toggle(r) }
        XCTAssertEqual(m.picked.count, 2)
        await m.kill()
        XCTAssertEqual(sent(fake, "ccm:diskram-kill"), [[.object(["targets": .array([.object(["pid": .number(10), "start": .string("s1")]), .object(["pid": .number(12), "start": .string("s3")])])])]])
        XCTAssertEqual(m.notice, .warning(L.f("m6.mem.partial", 1, 1)))
    }

    func testKillDeclinedAndLocked() async {
        let fake = FakeChannels(["ccm:diskram-snapshot": procs, "ccm:diskram-kill": json(#"{"ok":false,"killed":0,"error":"cancelled"}"#)])
        let m = await memory(fake)
        m.toggle(m.procs.value![0])
        await m.kill()
        XCTAssertEqual(m.notice, .cancelled)
        XCTAssertEqual(m.picked.count, 1)
        fake.set("ccm:diskram-kill", json(#"{"ok":false,"killed":0,"error":"locked","lock":"system"}"#))
        await m.kill()
        XCTAssertEqual(m.notice, .code("locked:system"))
    }

    func testRestartedProcessIsDroppedFromSelection() async {
        let fake = FakeChannels(["ccm:diskram-snapshot": procs])
        let m = await memory(fake)
        m.toggle(m.procs.value![0])
        fake.set("ccm:diskram-snapshot", json(#"{"ok":true,"procs":[{"pid":10,"start":"other","name":"x","ramBytes":1}]}"#))
        await m.load()
        XCTAssertTrue(m.picked.isEmpty)
        XCTAssertEqual(m.notice, .listChanged)
        await m.kill()
        XCTAssertEqual(fake.called("ccm:diskram-kill"), 0)
    }

    func testSelectionVerifyDropsChangedSizes() {
        var s = ToolSelection()
        s.toggle("a", size: 1)
        s.toggle("b", size: 2)
        XCTAssertFalse(s.verify([ToolItem(id: "a", size: 1), ToolItem(id: "b", size: 3)]))
        XCTAssertEqual(s.ids, ["a"])
    }

    func testReasonsNewEventsAndStrings() {
        XCTAssertEqual(DiskReason.text("weird-code"), "weird-code")
        XCTAssertNotEqual(DiskReason.text("some:2:EPERM"), "some:2:EPERM")
        XCTAssertNotEqual(DiskReason.text("EACCES"), "m6.reason.EACCES")
        for name in ["ccm:diskclean-progress", "ccm:diskmap-dupes-done", "ccm:diskmove-progress", "ccm:diskmap-schedule"] {
            XCTAssertTrue(ChannelEventBridge.forwarded.contains(name))
        }
        for tab in DiskTab.allCases {
            XCTAssertNotEqual(L.s("m6.tab.\(tab.rawValue)"), "m6.tab.\(tab.rawValue)")
        }
    }
}
