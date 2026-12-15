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
    func bookmarks() -> [HubBookmark] { [] }
    func toggleBookmark(line: Int) -> HubBookmarkToggle? { nil }
}

final class FakeHub: TerminalHub {
    let pane = FakePane()
    let owned: [Int: String]
    let menu: HubMenu?
    let accept: Bool
    let opened = Mutex<[HubOpen]>([])
    let keys = Mutex<[(String, [UInt8])]>([])
    let answers = Mutex<[(String, Int)]>([])

    init(owned: [Int: String], menu: HubMenu? = nil, accept: Bool = true) {
        self.owned = owned
        self.menu = menu
        self.accept = accept
    }

    func open(_ what: HubOpen, cols: Int, rows: Int) async -> HubSession? {
        opened.withLock { $0.append(what) }
        return HubSession(pane: pane, events: AsyncStream<HubEvent> { cont in cont.finish() })
    }

    func ownerOf(_ pid: Int) async -> String? { owned[pid] }

    func sendKeys(owner: String, bytes: [UInt8]) async -> Bool {
        keys.withLock { $0.append((owner, bytes)) }
        return accept
    }

    func menuChoices(owner: String) async -> HubMenu? { menu }

    func answerMenu(owner: String, item: Int) async -> Bool {
        answers.withLock { $0.append((owner, item)) }
        return accept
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

    func testHubPaneInputSendsKeysToTheOwnerWithoutOpeningAPane() async {
        let hub = FakeHub(owned: [42: "pane-1"])
        let input = HubPaneInput(hub: hub) { _ in 42 }
        let result = await input.insert("hello\n", into: .session(SessionRef(id: "s1")))
        XCTAssertEqual(result, .pasted)
        XCTAssertTrue(hub.opened.withLock { $0 }.isEmpty)
        let sent = hub.keys.withLock { $0 }
        XCTAssertEqual(sent.map(\.0), ["pane-1"])
        XCTAssertEqual(sent.map(\.1), [PasteText.bracketed("hello")])
    }

    func testHubPaneInputRefusesWithoutAnOwnerOrWhenKeysAreRefused() async {
        let none = FakeHub(owned: [:])
        let r1 = await HubPaneInput(hub: none) { _ in 42 }.insert("x", into: .session(SessionRef(id: "s1")))
        XCTAssertEqual(r1, .unavailable)
        XCTAssertTrue(none.keys.withLock { $0 }.isEmpty)
        let r2 = await HubPaneInput(hub: none) { _ in 42 }.insert("x", into: .tab("t1"))
        XCTAssertEqual(r2, .unavailable)
        let refused = FakeHub(owned: [42: "p"], accept: false)
        let r3 = await HubPaneInput(hub: refused) { _ in 42 }.insert("x", into: .session(SessionRef(id: "s1")))
        XCTAssertEqual(r3, .unavailable)
        let r4 = await HubPaneInput(hub: FakeHub(owned: [42: "p"])) { _ in 42 }.insert("  \n", into: .session(SessionRef(id: "s1")))
        XCTAssertEqual(r4, .unavailable)
        let remote = await HubPaneInput(hub: FakeHub(owned: [42: "p"])) { _ in 42 }.reply("x", session: SessionRef(machine: "m2", id: "s1"))
        XCTAssertEqual(remote, .refused)
    }

    func testTypeKeyAnswersThroughTheMenuWhenItMatchesAndTypesOtherwise() async {
        let menu = HubMenu(owner: "p", kind: "permission", agent: "claude", question: "Run?", numbered: true, items: [
            HubMenuItem(index: 1, label: "Yes"), HubMenuItem(index: 2, label: "No"), HubMenuItem(index: 3, label: "Other", isOther: true),
        ])
        let hub = FakeHub(owned: [42: "p"], menu: menu)
        let input = HubPaneInput(hub: hub) { _ in 42 }
        let ref = SessionRef(id: "s1")
        let a = await input.type(key: "2", session: ref)
        XCTAssertEqual(a, .sent)
        XCTAssertEqual(hub.answers.withLock { $0 }.map(\.1), [2])
        XCTAssertTrue(hub.keys.withLock { $0 }.isEmpty)
        let b = await input.type(key: "3", session: ref)
        XCTAssertEqual(b, .sent)
        XCTAssertEqual(hub.answers.withLock { $0 }.count, 1)
        XCTAssertEqual(hub.keys.withLock { $0 }.map(\.1), [Array("3".utf8)])
        let c = await input.type(key: "ab", session: ref)
        XCTAssertEqual(c, .refused)
    }

    func testReplySendsTheTextWithEnterToTheOwner() async {
        let hub = FakeHub(owned: [42: "p"])
        let r = await HubPaneInput(hub: hub) { _ in 42 }.reply("ok go\r\n", session: SessionRef(id: "s1"))
        XCTAssertEqual(r, .sent)
        XCTAssertEqual(hub.keys.withLock { $0 }.map(\.1), [HubPaneInput.replyBytes("ok go")])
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
