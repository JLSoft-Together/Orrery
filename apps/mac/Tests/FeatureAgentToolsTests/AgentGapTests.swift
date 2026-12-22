import XCTest
import OrreryBridge
@testable import FeatureAgentTools

private final class GateChannels: Channels, @unchecked Sendable {
    private let lock = NSLock()
    let inner: FakeChannels
    private let held: String
    private var waiting: CheckedContinuation<Void, Never>?

    init(_ inner: FakeChannels, hold: String) {
        self.inner = inner
        held = hold
    }

    var pending: Bool { lock.withLock { waiting != nil } }

    func release() {
        let c = lock.withLock {
            defer { waiting = nil }
            return waiting
        }
        c?.resume()
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        let reply = await inner.call(channel, args)
        if channel == held { await withCheckedContinuation { c in lock.withLock { waiting = c } } }
        return reply
    }
}

private func json(_ text: String) -> JSONValue { JSONValue.parse(text)! }

private let secret = "s3cretTokenValue_0123456789"

@MainActor
final class AgentGapTests: XCTestCase {
    private func wait(_ done: @escaping () -> Bool) async {
        for _ in 0..<500 where !done() { try? await Task.sleep(for: .milliseconds(10)) }
        XCTAssertTrue(done())
    }

    private func fake(_ extra: [String: String] = [:]) -> FakeChannels {
        var replies = ["ccm:ext-status": #"{"cli":true}"#, "ccm:ext-mcp": #"{"servers":[]}"#, "ccm:ext-install": #"{"ok":true}"#, "ccm:ext-source": #"{"ok":true}"#]
        replies.merge(extra) { _, b in b }
        return FakeChannels(replies.mapValues(json))
    }

    private func sent(_ f: FakeChannels, _ channel: String) -> [[JSONValue]] { f.calls.filter { $0.0 == channel }.map(\.1) }

    private func entry(_ id: String) -> McpEntry { McpEntry.all.first { $0.id == id }! }

    func testMcpCatalogMatchesTheHostCatalog() throws {
        let apps = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../..").standardized
        let data = try Data(contentsOf: apps.appendingPathComponent("core/crates/core-desk/src/extensions/catalog.json"))
        let host = (try JSONDecoder().decode(JSONValue.self, from: data).array ?? []).filter { ["http", "stdio"].contains($0["install"]?["type"]?.string) }
        XCTAssertEqual(host.compactMap { $0["id"]?.string }, McpEntry.all.map(\.id))
        for (e, raw) in zip(McpEntry.all, host) {
            XCTAssertEqual(raw["server"]?.string, e.server, e.id)
            XCTAssertEqual(raw["match"]?.array?.compactMap(\.string), e.match, e.id)
            XCTAssertEqual(raw["prereqs"]?.array?.compactMap(\.string), e.prereqs, e.id)
            XCTAssertEqual(raw["scopes"]?.array?.compactMap(\.string) ?? ["user", "project", "local"], e.scopes, e.id)
            let fields = (raw["fields"]?.array ?? []).map {
                McpField(key: $0["key"]?.string ?? "", secret: $0["secret"]?.bool == true, required: $0["required"]?.bool == true, pattern: $0["pattern"]?.string ?? "", fallback: $0["default"]?.string ?? "")
            }
            XCTAssertEqual(fields, e.fields, e.id)
        }
    }

    func testMcpSecretIsSentOnceThenForgottenAndNeverShownInErrors() async {
        let f = fake(["ccm:ext-install": "{\"ok\":false,\"code\":\"failed\",\"detail\":\"bad value \(secret) here\"}"])
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: f))
        m.openForm(entry("github"))
        await m.install(entry("github"))
        XCTAssertEqual(m.invalid, "GITHUB_PAT")
        m.values["GITHUB_PAT"] = "has space"
        await m.install(entry("github"))
        XCTAssertTrue(sent(f, "ccm:ext-install").isEmpty)
        m.values["GITHUB_PAT"] = " \(secret) "
        await m.install(entry("github"))
        XCTAssertEqual(sent(f, "ccm:ext-install"), [[json("{\"id\":\"github\",\"values\":{\"GITHUB_PAT\":\"\(secret)\"},\"scope\":\"user\",\"dir\":\"/p\"}")]])
        XCTAssertTrue(m.values.isEmpty)
        XCTAssertFalse(m.fail!.message.contains(secret))
        f.fail("ccm:ext-install", .failed("boom \(secret)"))
        m.values["GITHUB_PAT"] = secret
        await m.install(entry("github"))
        XCTAssertFalse(m.fail!.message.contains(secret))
    }

    func testUserOnlyServerIgnoresTheChosenScopeAndCancelledConfirmStaysSilent() async {
        let f = fake(["ccm:ext-install": #"{"ok":false,"code":"cancelled"}"#])
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: f))
        m.installScope = "project"
        await m.install(entry("orrery"))
        XCTAssertEqual(sent(f, "ccm:ext-install")[0][0]["scope"]?.string, "user")
        XCTAssertNil(m.fail)
        XCTAssertFalse(m.added)
        XCTAssertTrue(sent(f, "ccm:ext-mcp").isEmpty)
    }

    func testBadSourcesAreNeverSent() async {
        let f = fake()
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: f))
        for repo in ["", "owner", "owner/repo; rm -rf /", "-x/y"] {
            m.form.repo = repo
            await m.addSource()
            XCTAssertEqual(m.sourceInvalid, "repo", repo)
        }
        m.form.kind = .plugin
        for id in ["name", "a@b@c", "$(x)@m", "a @m"] {
            m.form.plugin = id
            await m.addSource()
            XCTAssertEqual(m.sourceInvalid, "plugin", id)
        }
        m.form.kind = .mcp
        m.form.name = "bad name"
        await m.addSource()
        XCTAssertEqual(m.sourceInvalid, "name")
        m.form.name = "srv"
        for url in ["ftp://x/y", "https://", "https://u:p@host/x", "https://host/a b", "file:///etc/passwd", "host/mcp"] {
            m.form.url = url
            await m.addSource()
            XCTAssertEqual(m.sourceInvalid, "url", url)
        }
        m.form.url = "https://example.com/mcp"
        for header in ["nocolon", "A: x\r\nB: y", "A: \"quoted\"", "A: back\\slash", "Bad Name: x"] {
            m.form.header = header
            await m.addSource()
            XCTAssertEqual(m.sourceInvalid, "header", header)
        }
        XCTAssertTrue(sent(f, "ccm:ext-source").isEmpty)
    }

    func testCustomServerHeaderIsDroppedAfterSendingAndMasked() async {
        let f = fake(["ccm:ext-source": "{\"ok\":false,\"code\":\"failed\",\"detail\":\"rejected \(secret)\"}"])
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: f))
        m.form.kind = .mcp
        m.form.name = "srv"
        m.form.url = "https://example.com/mcp"
        m.form.header = "X-Key: \(secret)"
        await m.addSource()
        XCTAssertEqual(sent(f, "ccm:ext-source"), [[json("{\"type\":\"mcp\",\"name\":\"srv\",\"url\":\"https://example.com/mcp\",\"header\":\"X-Key: \(secret)\",\"scope\":\"user\",\"dir\":\"/p\"}")]])
        XCTAssertEqual(m.form.header, "")
        XCTAssertFalse(m.fail!.message.contains(secret))
    }

    func testMarketplaceOffersPluginsAndInstallsOnlyTheClickedOne() async {
        let f = fake(["ccm:ext-source": #"{"ok":true,"marketplace":"mk","plugins":[{"id":"a@mk","name":"a","marketplace":"mk","description":"d"},{"id":"bad id","name":"x"}]}"#])
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: f))
        m.form.repo = "owner/repo"
        await m.addSource()
        XCTAssertEqual(m.offers?.plugins.map(\.id), ["a@mk"])
        XCTAssertEqual(sent(f, "ccm:ext-source"), [[json(#"{"type":"marketplace","repo":"owner/repo"}"#)]])
        m.installScope = "local"
        await m.installOffered(m.offers!.plugins[0])
        XCTAssertEqual(sent(f, "ccm:ext-source").last, [json(#"{"type":"plugin","ids":["a@mk"],"scope":"local","dir":"/p"}"#)])
    }

    func testLateExtensionReplyAfterCloseIsDropped() async {
        let f = fake(["ccm:ext-source": #"{"ok":true,"marketplace":"mk","plugins":[{"id":"a@mk","name":"a"}]}"#])
        let gate = GateChannels(f, hold: "ccm:ext-source")
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: gate))
        m.form.repo = "owner/repo"
        let task = Task { await m.addSource() }
        await wait { gate.pending }
        m.closing()
        gate.release()
        await task.value
        XCTAssertNil(m.offers)
        XCTAssertFalse(m.added)
        XCTAssertNil(m.busy)
    }

    func testImportModesAndLateImportAfterCloseWritesNothing() async {
        let items = [Prompt(id: "1", title: "Review", body: "old")]
        let plan = PromptImport(drafts: [PromptDraft(title: "review ", body: "n1"), PromptDraft(title: "Ship", body: "n2"), PromptDraft(title: "ship", body: "n3")], skipped: 0)
        XCTAssertEqual(plan.twins(in: items), 2)
        XCTAssertEqual(plan.steps(in: items, mode: .both).compactMap(\.draft?.body), ["n1", "n2", "n3"])
        XCTAssertEqual(plan.steps(in: items, mode: .skip).compactMap(\.draft?.body), ["n2"])
        let over = plan.steps(in: items, mode: .overwrite)
        XCTAssertEqual(over.compactMap(\.draft?.body), ["n1", "n3"])
        XCTAssertEqual(over.map(\.replace), ["1", nil, nil])

        let f = fake(["ccm:prompts-import": #"{"ok":true,"data":{"prompts":[{"title":"Review","body":"new"}]}}"#])
        let gate = GateChannels(f, hold: "ccm:prompts-import")
        let store = PromptStore(defaults: UserDefaults(suiteName: "agent-gap-\(UUID().uuidString)")!)
        await store.save(PromptDraft(title: "Review", body: "old"))
        let m = HandoffModel(root: "/p", hub: ChannelHub(channels: gate))
        let late = Task { await m.importFile(store) }
        await wait { gate.pending }
        m.closing()
        gate.release()
        await late.value
        XCTAssertNil(m.note)
        await m.resolveImport(.overwrite, store)
        XCTAssertEqual(store.items.map(\.body), ["old"])
        let again = Task { await m.importFile(store) }
        await wait { gate.pending }
        gate.release()
        await again.value
        XCTAssertEqual(m.note, .duplicates(1))
        m.cancelImport()
        await m.resolveImport(.overwrite, store)
        XCTAssertEqual(store.items.map(\.body), ["old"])
        let third = Task { await m.importFile(store) }
        await wait { gate.pending }
        gate.release()
        await third.value
        await m.resolveImport(.overwrite, store)
        XCTAssertEqual(store.items.map(\.body), ["new"])
    }

    func testQueueReportsTheTwinPosition() {
        var q = PaneQueue()
        q.add("one")
        q.add("two")
        XCTAssertEqual(q.position(of: "  two\n"), 2)
        XCTAssertNil(q.position(of: "three"))
    }

    func testResumeLineRejectsNamesThatCouldSubmitOrEscape() {
        XCTAssertNotNil(HandoffResume.line("HANDOFF-2026-12-22-1745.md"))
        for bad in ["HANDOFF\n.md", "HANDOFF-a.md\n", "HANDOFF\r1.md", "HANDOFF a.md", "HANDOFF..md", "HANDOFF/x.md", "notes.md", "HANDOFF\u{1b}.md"] {
            XCTAssertNil(HandoffResume.line(bad), bad)
        }
        let line = HandoffResume.line("HANDOFF-a.md")!
        XCTAssertFalse(line.contains { $0.isNewline })
        XCTAssertTrue(line.contains(".planning/HANDOFF-a.md"))
    }

    private final class Pane {
        var sessions: [TerminalSession] = []
        var owners: [Int: String] = [:]
        var open = true
        var pasted: [String] = []
        var gaveUp: [String] = []
        var asked = 0
    }

    private func fill(_ pane: Pane) -> HandoffFill {
        HandoffFill(line: "Read x", ports: HandoffFill.Ports(
            sessions: { pane.sessions },
            owner: { pid in
                pane.asked += 1
                return pane.owners[pid]
            },
            paneId: { "p1" },
            open: { pane.open },
            paste: { pane.pasted.append($0); return true },
            gaveUp: { pane.gaveUp.append($0) }
        ))
    }

    private func agent(_ id: String, pid: Int, status: SessionStatus) -> TerminalSession {
        var s = TerminalSession(id: id, title: id, provider: .claude, status: status)
        s.processId = pid
        return s
    }

    func testHandoffFillsOnlyTheIdleAgentOfThatPaneAndNeverSubmits() async {
        let pane = Pane()
        pane.owners = [1: "other", 2: "p1"]
        pane.sessions = [agent("a", pid: 1, status: .idle), agent("b", pid: 2, status: .waiting)]
        let f = fill(pane)
        f.start(interval: .milliseconds(2), attempts: 100_000)
        await wait { pane.asked > 2 }
        XCTAssertTrue(pane.pasted.isEmpty)
        pane.sessions[1].status = .idle
        await wait { !pane.pasted.isEmpty }
        XCTAssertEqual(pane.pasted, ["Read x"])
        XCTAssertTrue(pane.gaveUp.isEmpty)
        f.cancel()
    }

    func testHandoffGivesUpWithoutPastingAndStaysQuietWhenPaneClosed() async {
        let pane = Pane()
        fill(pane).start(interval: .milliseconds(1), attempts: 3)
        let kept = fill(pane)
        kept.start(interval: .milliseconds(1), attempts: 3)
        await wait { !pane.gaveUp.isEmpty }
        XCTAssertTrue(pane.pasted.isEmpty)
        let closed = Pane()
        closed.open = false
        closed.sessions = [agent("a", pid: 1, status: .idle)]
        closed.owners = [1: "p1"]
        let g = fill(closed)
        g.start(interval: .milliseconds(1), attempts: 3)
        try? await Task.sleep(for: .milliseconds(100))
        XCTAssertTrue(closed.pasted.isEmpty && closed.gaveUp.isEmpty)
    }
}
