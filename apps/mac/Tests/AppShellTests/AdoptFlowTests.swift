import Synchronization
import XCTest
import OrreryBridge
import OrreryUI
import FeatureWorkspace
@testable import Router
@testable import AppShell

final class AdoptChannels: Channels, Sendable {
    private let store = Mutex<(replies: [String: JSONValue], log: [String])>(([:], []))

    func set(_ op: String, _ reply: JSONValue) {
        store.withLock { $0.replies[op] = reply }
    }

    func count(_ op: String) -> Int {
        store.withLock { s in s.log.filter { $0 == op }.count }
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        guard channel == AdoptChannel.name, let op = args.first?["op"]?.string else { return .failure(.offline) }
        return store.withLock { s in
            s.log.append(op)
            return s.replies[op].map { .success($0) } ?? .failure(.offline)
        }
    }
}

@MainActor
final class AdoptFlowTests: XCTestCase {
    private let ref = SessionRef(id: "t1")

    private func makeApp(_ channels: AdoptChannels) -> AppModel {
        let suite = "adopt.flow.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        d.removePersistentDomain(forName: suite)
        let app = AppModel(monitor: MonitorStore(source: FixtureSource()), theme: ThemeStore(defaults: d), defaults: d)
        app.workspace.layout = WorkspaceLayout()
        app.channels.channels = channels
        app.wireAdopt()
        return app
    }

    private func flow(_ stage: String, preset: String = "claude", fresh: Bool = false, cwd: String = "/w/app", flow: String = "adopt-1") -> JSONValue {
        .object([
            "ok": .bool(true), "kind": .string("flow"), "flow": .string(flow), "terminalId": .string("t1"), "sessionId": .string("0f8c2a8e-1111"),
            "preset": .string(preset), "cwd": .string(cwd), "title": .string("Fix login"), "stage": .string(stage), "fresh": .bool(fresh),
        ])
    }

    private func emit(_ app: AppModel, _ payload: JSONValue) {
        app.channels.emit(ChannelEvent(name: AdoptChannel.event, payload: payload))
    }

    private func started(_ plan: String) -> JSONValue {
        .object(["ok": .bool(true), "plan": .string(plan), "terminalId": .string("t1"), "title": .string("Fix login"), "stamp": .string("s1")])
    }

    private func confirmRequest(_ app: AppModel) -> ConfirmRequest? {
        if case .confirm(let r) = app.overlay { return r }
        return nil
    }

    private func settle() async {
        for _ in 0..<20 { await Task.yield() }
        try? await Task.sleep(for: .milliseconds(50))
    }

    func testStartAsksOnceThenConfirmSendsOneConfirm() async {
        let ch = AdoptChannels()
        ch.set("start", started("busy"))
        ch.set("confirm", flow("waiting"))
        let app = makeApp(ch)
        await app.askAdopt(ref)
        XCTAssertEqual(ch.count("confirm"), 0)
        let request = confirmRequest(app)
        XCTAssertEqual(request?.confirmTitle, L.s("adopt.waitOpen"))
        XCTAssertEqual(request?.destructive, false)
        request?.run()
        request?.run()
        await settle()
        XCTAssertEqual(ch.count("confirm"), 1)
        XCTAssertNil(app.overlay)
        XCTAssertEqual(app.adopt.state.flows.map(\.stage), ["waiting"])
        await app.askAdopt(ref)
        XCTAssertEqual(ch.count("start"), 1)
        XCTAssertTrue(app.workspace.layout.allTabs.isEmpty)
    }

    func testNothingRunsWithoutAClick() async {
        let ch = AdoptChannels()
        let app = makeApp(ch)
        emit(app, .object(["kind": .string("external"), "ids": .array([.string("t1")])]))
        await settle()
        XCTAssertEqual(ch.count("start") + ch.count("confirm"), 0)
        XCTAssertEqual(app.rail.external, ["t1"])
        XCTAssertEqual(app.inbox.external, ["t1"])
    }

    func testStartErrorAndOfflineShowTheReason() async {
        let ch = AdoptChannels()
        ch.set("start", .object(["ok": .bool(false), "error": .string("inPane")]))
        let app = makeApp(ch)
        await app.askAdopt(ref)
        XCTAssertNil(app.overlay)
        XCTAssertTrue(app.toast?.title.hasSuffix(L.s("adopt.r.inPane")) == true)
        app.channels.channels = AdoptChannels()
        await app.askAdopt(ref)
        XCTAssertTrue(app.toast?.title.hasSuffix(L.s("adopt.r.unavailable")) == true)
    }

    func testOpenFromEventAndReplyOpensExactlyOneResumePane() async {
        let ch = AdoptChannels()
        ch.set("start", started("gone"))
        ch.set("confirm", flow("open"))
        let app = makeApp(ch)
        await app.askAdopt(ref)
        confirmRequest(app)?.run()
        emit(app, flow("open"))
        await settle()
        emit(app, flow("open"))
        let tabs = app.workspace.layout.allTabs
        XCTAssertEqual(tabs.map(\.command), ["claude --resume 0f8c2a8e-1111"])
        XCTAssertEqual(tabs.first?.cwd, "/w/app")
        XCTAssertEqual(app.page, .workspace)
    }

    func testFreshOpensANewAgentAndLeavesBlankPanesAlone() async {
        let app = makeApp(AdoptChannels())
        app.newShell()
        let blank = app.workspace.layout.allTabs[0].id
        emit(app, flow("open", preset: "codex", fresh: true))
        let tabs = app.workspace.layout.allTabs
        XCTAssertEqual(tabs.count, 2)
        XCTAssertEqual(tabs.last?.command, "codex")
        XCTAssertNotEqual(app.workspace.focusedTab?.id, blank)
    }

    func testOpenReplacesTheAttachedSessionTab() {
        let app = makeApp(AdoptChannels())
        app.openSession(ref)
        emit(app, flow("open"))
        XCTAssertEqual(app.workspace.layout.allTabs.map(\.session), [nil])
    }

    func testUnsafeOrUnknownOpenNeverLaunches() {
        let app = makeApp(AdoptChannels())
        emit(app, flow("open", preset: "shell", flow: "a"))
        emit(app, flow("open", cwd: "", flow: "b"))
        XCTAssertTrue(app.workspace.layout.allTabs.isEmpty)
        XCTAssertTrue(app.toast?.title.hasSuffix(L.s("adopt.r.provider")) == true)
    }

    func testCancelSendsTheFlowIdAndFailedEventShowsReason() async {
        let ch = AdoptChannels()
        ch.set("cancel", flow("canceled"))
        let app = makeApp(ch)
        emit(app, flow("waiting"))
        app.cancelAdopt("adopt-1")
        await settle()
        XCTAssertEqual(ch.count("cancel"), 1)
        XCTAssertTrue(app.adopt.state.flows.isEmpty)
        XCTAssertEqual(app.toast?.title, L.f("adopt.canceled", "Fix login"))
        var failed = flow("failed", flow: "adopt-2")
        if case .object(var o) = failed { o["reason"] = .string("timeout"); failed = .object(o) }
        emit(app, failed)
        XCTAssertTrue(app.toast?.title.hasSuffix(L.s("adopt.r.timeout")) == true)
    }

    func testSyncReadsListAndFlowsOnce() async {
        let ch = AdoptChannels()
        ch.set("list", .object(["ok": .bool(true), "external": .array([.string("t1")])]))
        ch.set("flows", .object(["ok": .bool(true), "flows": .array([flow("asking")])]))
        let app = makeApp(ch)
        app.syncAdoptIfNeeded()
        app.syncAdoptIfNeeded()
        await settle()
        app.syncAdoptIfNeeded()
        XCTAssertEqual(ch.count("list"), 1)
        XCTAssertEqual(app.rail.external, ["t1"])
        XCTAssertEqual(app.adopt.state.flows.map(\.stage), ["asking"])
    }

    func testRailMenuOffersOpenInOrreryOnlyForExternalSessions() {
        let suite = "adopt.menu.\(UUID().uuidString)"
        let d = UserDefaults(suiteName: suite)!
        let app = AppModel(monitor: MonitorStore(source: FixtureSource(), seed: SampleData.snapshot()), theme: ThemeStore(defaults: d), defaults: d)
        app.wireAdopt()
        let id = SampleData.snapshot().terminals[0].id
        let target = SessionRef(id: id)
        XCTAssertFalse(app.sessionMenu(target).contains { $0.id == "adopt" })
        emit(app, .object(["kind": .string("external"), "ids": .array([.string(id)])]))
        XCTAssertTrue(app.sessionMenu(target).contains { $0.id == "adopt" })
    }
}
