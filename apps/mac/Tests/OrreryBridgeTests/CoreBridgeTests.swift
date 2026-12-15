import XCTest
import Synchronization
@testable import OrreryBridge

final class FakePane: HubPane {
    let sent = Mutex<[[UInt8]]>([])
    let detached = Mutex(0)

    func input(_ bytes: [UInt8]) -> Bool {
        sent.withLock { $0.append(bytes) }
        return true
    }

    func resize(cols: Int, rows: Int) {}
    func detach() { detached.withLock { $0 += 1 } }
    func kill() {}
}

final class FakeHub: TerminalHub {
    let pane = FakePane()
    let owned: [Int: String]
    let ready: Bool
    let opened = Mutex<[HubOpen]>([])

    init(owned: [Int: String], ready: Bool = true) {
        self.owned = owned
        self.ready = ready
    }

    func open(_ what: HubOpen, cols: Int, rows: Int) async -> HubSession? {
        opened.withLock { $0.append(what) }
        let ready = ready
        let events = AsyncStream<HubEvent> { cont in
            if ready { cont.yield(.ready(id: "p1", pid: 7, cwd: "/w", replay: false)) }
        }
        return HubSession(pane: pane, events: events)
    }

    func owners(_ pids: [Int]) async -> [Int: String] {
        owned.filter { pids.contains($0.key) }
    }
}

final class CoreBridgeTests: XCTestCase {
    func testNativeDefaultsKeepTheOwnersPortAndDataDirAway() {
        let base = URL(fileURLWithPath: "/Users/x/Library/Application Support")
        let empty = CoreEnv.defaults([:], appSupport: base)
        XCTAssertEqual(empty["CCM_DATA_DIR"], "/Users/x/Library/Application Support/ccm-native-dev")
        XCTAssertEqual(empty["CCM_PORT"], "4427")
        XCTAssertEqual(CoreEnv.defaults(["CCM_PORT": "4317", "CCM_DATA_DIR": "/tmp/a"], appSupport: base), ["CCM_PORT": "4427"])
        XCTAssertEqual(CoreEnv.defaults(["CCM_PORT": "4419", "CCM_DATA_DIR": "/tmp/a"], appSupport: base), ["CCM_PORT": "4427"])
        XCTAssertEqual(CoreEnv.defaults(["CCM_PORT": "5000", "CCM_DATA_DIR": "/tmp/a"], appSupport: base), [:])
    }

    func testSlotWakesWaitersOnFailure() async {
        let slot = CoreSlot()
        let phase = await slot.phase
        XCTAssertEqual(phase, .waiting)
        async let waited = slot.wait()
        try? await Task.sleep(for: .milliseconds(20))
        await slot.fail()
        let got = await waited
        XCTAssertNil(got)
        let after = await slot.phase
        XCTAssertEqual(after, .failed)
    }

    func testHubPlanPicksAttachShellOrAgent() {
        XCTAssertEqual(HubPlan.open(owner: "p9", hasSession: true, cwd: "/w", command: nil), .attach(id: "p9", view: false))
        XCTAssertEqual(HubPlan.open(owner: nil, hasSession: true, cwd: "/w", command: nil), .shell(cwd: "/w"))
        XCTAssertEqual(HubPlan.open(owner: nil, hasSession: false, cwd: "/w", command: nil), .shell(cwd: "/w"))
        XCTAssertEqual(HubPlan.open(owner: nil, hasSession: false, cwd: "/w", command: "claude --model opus"), .agent(preset: "claude", cwd: "/w", model: "opus"))
        XCTAssertEqual(HubPlan.open(owner: nil, hasSession: false, cwd: nil, command: "codex -m gpt-5"), .agent(preset: "codex", cwd: nil, model: "gpt-5"))
        XCTAssertNil(HubPlan.open(owner: nil, hasSession: false, cwd: nil, command: AgentCommand.codexReview))
        XCTAssertNil(HubPlan.open(owner: nil, hasSession: false, cwd: nil, command: "claude; rm -rf ~"))
        XCTAssertFalse(HubOpen.attach(id: "a", view: false).spawned)
        XCTAssertTrue(HubOpen.shell(cwd: nil).spawned)
    }

    func testPasteIsBracketedWithoutEnterOrEscape() {
        let bytes = PasteText.bracketed("fix it\u{1b}[201~\r\n\n")
        let text = String(decoding: bytes, as: UTF8.self)
        XCTAssertEqual(text, "\u{1b}[200~fix it[201~\u{1b}[201~")
        XCTAssertFalse(text.hasSuffix("\r"))
        XCTAssertFalse(text.contains("\n"))
    }

    func testHubPaneInputPastesIntoTheOwnedPaneAndDetaches() async {
        let hub = FakeHub(owned: [42: "pane-1"])
        let input = HubPaneInput(hub: hub) { _ in 42 }
        let result = await input.insert("hello\n", into: .session(SessionRef(id: "s1")))
        XCTAssertEqual(result, .pasted)
        XCTAssertEqual(hub.opened.withLock { $0 }, [.attach(id: "pane-1", view: true)])
        XCTAssertEqual(hub.pane.sent.withLock { $0 }, [PasteText.bracketed("hello")])
        XCTAssertEqual(hub.pane.detached.withLock { $0 }, 1)
    }

    func testHubPaneInputRefusesWithoutAnOwnerOrReady() async {
        let none = FakeHub(owned: [:])
        let r1 = await HubPaneInput(hub: none) { _ in 42 }.insert("x", into: .session(SessionRef(id: "s1")))
        XCTAssertEqual(r1, .unavailable)
        XCTAssertTrue(none.opened.withLock { $0 }.isEmpty)
        let r2 = await HubPaneInput(hub: none) { _ in 42 }.insert("x", into: .tab("t1"))
        XCTAssertEqual(r2, .unavailable)
        let silent = FakeHub(owned: [42: "p"], ready: false)
        let r3 = await HubPaneInput(hub: silent, wait: .milliseconds(50)) { _ in 42 }.insert("x", into: .session(SessionRef(id: "s1")))
        XCTAssertEqual(r3, .unavailable)
        XCTAssertTrue(silent.pane.sent.withLock { $0 }.isEmpty)
        XCTAssertEqual(silent.pane.detached.withLock { $0 }, 1)
        let r4 = await HubPaneInput(hub: FakeHub(owned: [42: "p"])) { _ in 42 }.insert("  \n", into: .session(SessionRef(id: "s1")))
        XCTAssertEqual(r4, .unavailable)
    }

    func testRelayHoldsLiveMessagesUntilTheSnapshotIsOut() async {
        let relay = MonitorRelay()
        let (stream, cont) = AsyncStream.makeStream(of: SourceUpdate.self)
        relay.onMessage(json: #"{"seq":2,"events":[{"type":"terminal.removed","payload":{"id":"a"}}]}"#)
        relay.open(cont, snapshot: #"{"seq":1,"events":[{"type":"snapshot","payload":{"terminals":[],"agents":[],"activity":[]}}]}"#)
        relay.onMessage(json: #"{"seq":3,"events":[]}"#)
        relay.close()
        relay.onMessage(json: #"{"seq":4,"events":[]}"#)
        cont.finish()
        var seqs: [Int?] = []
        for await u in stream { if case .message(let m) = u { seqs.append(m.seq) } }
        XCTAssertEqual(seqs, [1, 2, 3])
    }
}
