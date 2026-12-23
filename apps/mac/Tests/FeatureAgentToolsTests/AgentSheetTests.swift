import XCTest
import OrreryBridge
@testable import FeatureAgentTools

private final class HeldChannels: Channels, @unchecked Sendable {
    private let lock = NSLock()
    private let inner: FakeChannels
    private var held: Set<String>
    private var waiting: [CheckedContinuation<Void, Never>] = []

    init(_ inner: FakeChannels, hold: Set<String>) {
        self.inner = inner
        held = hold
    }

    var pending: Int { lock.withLock { waiting.count } }

    func release() {
        let all = lock.withLock {
            held = []
            defer { waiting = [] }
            return waiting
        }
        all.forEach { $0.resume() }
    }

    func call(_ channel: String, _ args: [JSONValue]) async -> Result<JSONValue, ChannelError> {
        let reply = await inner.call(channel, args)
        if lock.withLock({ held.contains(channel) }) {
            await withCheckedContinuation { c in lock.withLock { waiting.append(c) } }
        }
        return reply
    }
}

private func json(_ text: String) -> JSONValue { JSONValue.parse(text)! }

private let token = "ghp_abcdefghijklmnopqrstuvwxyz012345"

@MainActor
final class AgentSheetTests: XCTestCase {
    private func wait(_ done: @escaping () -> Bool) async {
        for _ in 0..<500 where !done() { try? await Task.sleep(for: .milliseconds(10)) }
        XCTAssertTrue(done())
    }

    private func fake(_ replies: [String: String]) -> FakeChannels { FakeChannels(replies.mapValues(json)) }

    private func written(_ f: FakeChannels, _ channel: String) -> [[JSONValue]] { f.calls.filter { $0.0 == channel }.map(\.1) }

    func testMaskHidesTokensHeadersEnvAndUrls() {
        let cases = [
            "curl -H 'Authorization: Bearer abcdefgh12345678' x", "GITHUB_PAT=abcdef123456 npx server", "{\"DISCORD_TOKEN\":\"abc.def.ghi123\"}",
            "claude mcp add --api-key s3cretvalue99", "https://user:hunter2pass@host/x", "https://host/x?access_token=zzz999secret", "echo \(token)",
            "x-api-key: 1234567890abcdef",
        ]
        let secrets = ["abcdefgh12345678", "abcdef123456", "abc.def.ghi123", "s3cretvalue99", "hunter2pass", "zzz999secret", token, "1234567890abcdef"]
        for (text, secret) in zip(cases, secrets) { XCTAssertFalse(AgentMask.mask(text).contains(secret), text) }
        XCTAssertEqual(AgentMask.mask("npm test --watch"), "npm test --watch")
        XCTAssertEqual(AgentMask.mask("GODOT_PATH=/usr/bin/godot Basic configuration"), "GODOT_PATH=/usr/bin/godot Basic configuration")
        XCTAssertEqual(AgentMask.mask("Bearer ${ORRERY_TOKEN:-none}"), "Bearer ${ORRERY_TOKEN:-none}")
    }

    func testNotesKeepTypedTextWhenFileChangedOutside() async {
        let f = fake(["ccm:notes-read": #"{"ok":true,"text":"a\n"}"#, "ccm:notes-write": #"{"ok":true}"#])
        let m = ProjectNotesModel(root: "/p", hub: ChannelHub(channels: f))
        await m.refresh()
        m.draft = "mine\n"
        f.set("ccm:notes-read", json(#"{"ok":true,"text":"theirs\n"}"#))
        await m.save()
        XCTAssertTrue(m.conflict)
        XCTAssertEqual(m.draft, "mine\n")
        XCTAssertTrue(written(f, "ccm:notes-write").isEmpty)
        m.askOverwrite()
        XCTAssertEqual(m.confirm, .overwrite)
        m.confirm = nil
        await m.confirmed()
        XCTAssertTrue(written(f, "ccm:notes-write").isEmpty)
        m.askOverwrite()
        f.set("ccm:notes-read", json(#"{"ok":true,"text":"newer\n"}"#))
        await m.confirmed()
        XCTAssertTrue(written(f, "ccm:notes-write").isEmpty)
        XCTAssertEqual(m.disk, "newer\n")
        m.askOverwrite()
        await m.confirmed()
        XCTAssertEqual(written(f, "ccm:notes-write"), [[json(#"{"root":"/p","text":"mine\n"}"#)]])
        XCTAssertFalse(m.conflict)
        XCTAssertFalse(m.dirty)
    }

    private func notes(_ write: String) async -> (ProjectNotesModel, FakeChannels) {
        let f = fake(["ccm:notes-read": #"{"ok":true,"text":"a","mtimeMs":1234567890123.5}"#, "ccm:notes-write": write])
        let m = ProjectNotesModel(root: "/p", hub: ChannelHub(channels: f))
        await m.refresh()
        m.draft = "mine"
        return (m, f)
    }

    func testNotesSendTheMtimeTheyRead() async {
        let (m, f) = await notes(#"{"ok":true,"mtimeMs":2}"#)
        await m.save()
        XCTAssertEqual(written(f, "ccm:notes-write").first?.first?["expectedMtime"], .number(1234567890123.5))
        XCTAssertFalse(m.dirty)
    }

    func testNotesConflictFromTheCoreKeepsTheTypedText() async {
        let (m, f) = await notes(#"{"ok":false,"error":"conflict"}"#)
        let held = HeldChannels(f, hold: ["ccm:notes-write"])
        let model = ProjectNotesModel(root: "/p", hub: ChannelHub(channels: held))
        await model.refresh()
        model.draft = "mine"
        let task = Task { await model.save() }
        await wait { held.pending == 1 }
        f.set("ccm:notes-read", json(#"{"ok":true,"text":"theirs","mtimeMs":9}"#))
        held.release()
        await task.value
        XCTAssertTrue(model.conflict)
        XCTAssertEqual(model.draft, "mine")
        XCTAssertEqual(model.disk, "theirs")
        XCTAssertNil(model.fail)
        f.set("ccm:notes-write", json(#"{"ok":true}"#))
        model.askOverwrite()
        await model.confirmed()
        XCTAssertEqual(written(f, "ccm:notes-write").last?.first?["expectedMtime"], .number(9))
        XCTAssertFalse(model.conflict)
        XCTAssertFalse(model.dirty)
        XCTAssertEqual(m.draft, "mine")
    }

    func testNotesConflictCanLoadTheNewVersion() async {
        let (m, f) = await notes(#"{"ok":false,"error":"conflict"}"#)
        await m.save()
        XCTAssertTrue(m.conflict)
        f.set("ccm:notes-read", json(#"{"ok":true,"text":"theirs","mtimeMs":9}"#))
        m.askReload()
        XCTAssertEqual(m.confirm, .reload)
        await m.confirmed()
        XCTAssertEqual(m.draft, "theirs")
        XCTAssertFalse(m.conflict)
    }

    func testNotesRefreshAdoptsCleanButNotDirtyAndReadErrorNeverWrites() async {
        let f = fake(["ccm:notes-read": #"{"ok":false,"error":"too-large"}"#])
        let m = ProjectNotesModel(root: "/p", hub: ChannelHub(channels: f))
        await m.refresh()
        m.draft = "x"
        await m.save()
        XCTAssertEqual(m.fail?.key, "m9.err.too-large")
        XCTAssertTrue(written(f, "ccm:notes-write").isEmpty)
        f.set("ccm:notes-read", json(#"{"ok":true,"text":"a"}"#))
        m.draft = ""
        await m.refresh()
        XCTAssertEqual(m.draft, "a")
        f.set("ccm:notes-read", json(#"{"ok":true,"text":"b"}"#))
        await m.refresh()
        XCTAssertEqual(m.draft, "b")
        m.draft = "typed"
        f.set("ccm:notes-read", json(#"{"ok":true,"text":"c"}"#))
        await m.refresh()
        XCTAssertEqual(m.draft, "typed")
        XCTAssertTrue(m.conflict)
    }

    func testLateReplyOfOldProjectIsDroppedAndDraftSurvivesSwitch() async {
        let f = fake([
            "ccm:ctx-sources": #"{"ok":true,"files":[{"path":"/a/CLAUDE.md","bytes":1}]}"#,
            "ccm:notes-read": #"{"ok":true,"text":""}"#,
        ])
        let held = HeldChannels(f, hold: ["ccm:ctx-sources"])
        let model = AgentToolsModel(hub: ChannelHub(channels: held))
        model.point(root: "/a", session: nil, others: [])
        let old = model.context
        let task = Task { await old.load() }
        await wait { held.pending == 1 }
        await model.notes.refresh()
        model.notes.draft = "keep me"
        model.point(root: "/b", session: nil, others: [])
        XCTAssertNil(model.context.sources.value)
        held.release()
        await task.value
        XCTAssertNil(model.context.sources.value)
        XCTAssertEqual(model.notes.draft, "")
        model.point(root: "/a", session: nil, others: [])
        XCTAssertEqual(model.notes.draft, "keep me")
    }

    func testPermRiskCoverageAndBreadth() {
        XCTAssertTrue(PermRules.isRisky("Bash"))
        XCTAssertTrue(PermRules.isRisky("Bash(rm -rf x)"))
        XCTAssertTrue(PermRules.isRisky("Bash(git push origin)"))
        XCTAssertTrue(PermRules.isRisky("Bash(a && b)"))
        XCTAssertTrue(PermRules.isRisky("Read(**)"))
        XCTAssertFalse(PermRules.isRisky("Bash(npm test:*)"))
        XCTAssertEqual(PermRules.breadth("Edit"), .wide)
        XCTAssertEqual(PermRules.breadth("Bash(*)"), .wide)
        XCTAssertEqual(PermRules.breadth("Bash(npm test:*)"), .prefix)
        XCTAssertEqual(PermRules.breadth("Read(src/a.ts)"), .narrow)
        let asks = [PermAsk(at: "1", tool: "Bash", rules: [], prefix: "npm test"), PermAsk(at: "2", tool: "Bash", rules: [], prefix: "rm")]
        let out = PermRules.advise(asks, shared: PermRuleSet(), local: PermRuleSet())
        XCTAssertEqual(out.filter(\.tickable).map(\.rule), ["Bash(npm test:*)"])
        let covered = PermRules.advise(asks, shared: PermRuleSet(allow: ["Bash(npm:*)"]), local: PermRuleSet())
        XCTAssertTrue(covered.allSatisfy { !$0.tickable })
    }

    func testPermWriteOnlyOnApplyAndCancelStaysSilent() async {
        let f = fake([
            "ccm:perm-read": #"{"ok":true,"root":"/p","asks":[{"at":"1","tool":"Bash","rules":[],"prefix":"npm test"}]}"#,
            "ccm:perm-allow": #"{"ok":false,"error":"cancelled"}"#,
        ])
        let m = PermModel(root: "/p", hub: ChannelHub(channels: f))
        await m.load()
        m.toggle("Bash(npm test:*)")
        m.input = "Bash(sudo x)"
        m.addCustom()
        XCTAssertEqual(m.inputError, "m9.perm.riskyRule")
        XCTAssertTrue(written(f, "ccm:perm-allow").isEmpty)
        await m.apply()
        XCTAssertNil(m.fail)
        XCTAssertNil(m.added)
        XCTAssertEqual(m.chosen, ["Bash(npm test:*)"])
        XCTAssertEqual(written(f, "ccm:perm-allow"), [[json(#"{"root":"/p","rules":["Bash(npm test:*)"]}"#)]])
        XCTAssertEqual(m.file, "/p/.claude/settings.local.json")
    }

    func testInstallErrorIsMaskedAndCancelIsSilent() async {
        let f = fake(["ccm:ext-install": "{\"ok\":false,\"code\":\"failed\",\"detail\":\"Authorization: Bearer \(token)\"}", "ccm:ext-status": #"{"cli":true}"#, "ccm:ext-mcp": #"{"servers":[]}"#])
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: f))
        await m.install(CatalogEntry.all[1])
        XCTAssertEqual(m.fail?.key, "m9.err.failed")
        XCTAssertFalse(m.fail!.message.contains(token))
        XCTAssertNil(m.busy)
        XCTAssertEqual(written(f, "ccm:ext-install"), [[json(#"{"id":"ui-ux-pro-max","values":{},"scope":"user","dir":"/p"}"#)]])
        f.set("ccm:ext-install", json(#"{"ok":false,"code":"cancelled"}"#))
        await m.install(CatalogEntry.all[1])
        XCTAssertNil(m.fail)
        f.fail("ccm:ext-install", .failed("boom token=\(token)"))
        await m.install(CatalogEntry.all[1])
        XCTAssertFalse(m.fail!.message.contains(token))
    }

    func testLoginNeedsConfirmAndRemoveGoesStraightToHost() async {
        let f = fake(["ccm:ext-login": #"{"ok":true}"#, "ccm:ext-remove": #"{"ok":true}"#, "ccm:ext-mcp": #"{"servers":[]}"#, "ccm:ext-status": #"{"cli":true}"#])
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: f))
        m.askLogin("bad name")
        XCTAssertNil(m.loginAsk)
        m.askLogin("linear")
        m.cancelLogin()
        await m.confirmLogin()
        XCTAssertTrue(written(f, "ccm:ext-login").isEmpty)
        m.askLogin("linear")
        await m.confirmLogin()
        XCTAssertEqual(written(f, "ccm:ext-login"), [[.string("linear"), .string("/p")]])
        await m.remove(InstalledPlugin(name: "a@b", scope: "local", enabled: true))
        XCTAssertEqual(written(f, "ccm:ext-remove"), [[json(#"{"kind":"plugin","name":"a@b","scope":"local","dir":"/p"}"#)]])
    }

    func testHooksCarryProjectDirAndMaskOutput() async {
        let f = fake([
            "ccm:hooks-list": "{\"ok\":true,\"rows\":[{\"id\":\"h1\",\"event\":\"Stop\",\"text\":\"echo \(token)\",\"source\":\"project\",\"enabled\":true,\"toggleable\":true,\"testable\":true}]}",
            "ccm:hooks-toggle": #"{"ok":false,"error":"cancelled"}"#,
            "ccm:hooks-test": "{\"ok\":true,\"code\":0,\"stdout\":\"API_KEY=\(token)\"}",
        ])
        let m = ExtensionsModel(root: "/p", hub: ChannelHub(channels: f))
        await m.loadHooks()
        let row = m.hooks.value!.rows[0]
        XCTAssertFalse(row.text.contains(token))
        await m.toggle(row)
        XCTAssertNil(m.fail)
        XCTAssertEqual(written(f, "ccm:hooks-toggle"), [[json(#"{"id":"h1","on":false,"dir":"/p"}"#)]])
        await m.test(row)
        XCTAssertFalse(m.ran["h1"]!.output.contains(token))
    }

    func testSessionToolsApplyOnlyChangedAndUsageMatchesToolNames() async {
        let f = fake([
            "ccm:ext-project": #"{"ok":true,"mcp":[{"name":"plugin:github:github","enabled":true},{"name":"idle","enabled":true},{"name":"orrery","enabled":true,"locked":true}],"plugins":[]}"#,
            "ccm:ext-session-usage": #"{"ok":true,"total":3,"servers":{"plugin_github_github":3}}"#,
            "ccm:ext-project-toggle": #"{"ok":true}"#,
        ])
        let m = SessionToolsModel(root: "/p", session: "abcdefgh", hub: ChannelHub(channels: f))
        await m.load()
        m.offUnused()
        XCTAssertEqual(m.changes, [json(#"{"kind":"mcp","name":"idle","enabled":false}"#)])
        XCTAssertTrue(written(f, "ccm:ext-project-toggle").isEmpty)
        await m.apply()
        XCTAssertEqual(written(f, "ccm:ext-project-toggle").count, 1)
        XCTAssertTrue(m.draft.isEmpty)
    }

    func testOverlapFindsSharedFilesAndDryRun() async {
        let f = fake([
            "ccm:overlap-files": #"{"ok":true,"branch":"main","files":["a.txt"]}"#,
            "ccm:overlap-dryrun": #"{"ok":true,"clean":false,"conflicts":["a.txt"]}"#,
        ])
        let m = SessionToolsModel(root: "/p", session: nil, hub: ChannelHub(channels: f))
        await m.scan([Checkout(cwd: "/q", label: "q")])
        let o = m.overlap!.value!.overlaps[0]
        XCTAssertEqual(o.files, ["a.txt"])
        XCTAssertFalse(m.canDryRun(o))
        var other = o
        other.branch = "feat"
        await m.dryRun(other)
        XCTAssertEqual(m.dry[other.id], .conflicts(["a.txt"]))
    }

    func testHandoffPreviewLateReplyAndPromptImportExport() async {
        let f = fake([
            "ccm:handoff-preview": "{\"ok\":true,\"lines\":[\"token=\(token)\"]}",
            "ccm:prompts-import": #"{"ok":true,"data":{"prompts":[{"title":"A","body":"b"},{"title":"A","body":"b"},{"title":"","body":""}]}}"#,
            "ccm:prompts-export": #"{"ok":true,"count":1}"#,
        ])
        let m = HandoffModel(root: "/p", hub: ChannelHub(channels: f))
        await m.open("HANDOFF-a.md")
        XCTAssertFalse(m.preview!.value![0].contains(token))
        let d = UserDefaults(suiteName: "agent-sheet-\(UUID().uuidString)")!
        let store = PromptStore(defaults: d)
        await m.importFile(store)
        XCTAssertEqual(m.note, .duplicates(1))
        XCTAssertTrue(store.items.isEmpty)
        await m.resolveImport(.skip, store)
        XCTAssertEqual(store.items.map(\.title), ["A"])
        XCTAssertEqual(m.note, .imported(added: 1, skipped: 2))
        await m.export(store)
        XCTAssertEqual(m.note, .exported(1))
        let sent = JSONValue.parse(written(f, "ccm:prompts-export")[0][0].string!)!
        XCTAssertEqual(sent["format"]?.string, PromptTransfer.format)
        f.set("ccm:prompts-import", json(#"{"ok":false,"error":"cancelled"}"#))
        await m.importFile(store)
        XCTAssertNil(m.note)
    }

    func testCatalogMatchesTheHostCatalog() throws {
        let apps = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../..").standardized
        let data = try Data(contentsOf: apps.appendingPathComponent("core/crates/core-desk/src/extensions/catalog.json"))
        let all = try JSONDecoder().decode(JSONValue.self, from: data).array ?? []
        let host = all.filter { $0["install"]?["type"]?.string == "plugins" }
        XCTAssertEqual(host.compactMap { $0["id"]?.string }, CatalogEntry.all.map(\.id))
        for (entry, raw) in zip(CatalogEntry.all, host) {
            XCTAssertEqual(raw["install"]?["repo"]?.string, entry.repo)
            XCTAssertEqual(raw["install"]?["marketplace"]?.string, entry.marketplace)
            XCTAssertEqual(raw["install"]?["plugins"]?.array?.compactMap(\.string), entry.plugins)
        }
    }
}
