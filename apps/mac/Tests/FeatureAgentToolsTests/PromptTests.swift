import XCTest
import OrreryBridge
@testable import FeatureAgentTools

@MainActor
final class PromptTests: XCTestCase {
    func defaults() -> UserDefaults {
        let name = "prompt-tests-\(UUID().uuidString)"
        let d = UserDefaults(suiteName: name)!
        d.removePersistentDomain(forName: name)
        return d
    }

    func testLimits() {
        XCTAssertNil(PromptRules.fits(PromptDraft(title: "t", body: "b")))
        XCTAssertEqual(PromptRules.fits(PromptDraft(title: " ", body: "b")), .title)
        XCTAssertEqual(PromptRules.fits(PromptDraft(title: String(repeating: "a", count: 81), body: "b")), .title)
        XCTAssertNil(PromptRules.fits(PromptDraft(title: String(repeating: "a", count: 80), body: "b")))
        XCTAssertEqual(PromptRules.fits(PromptDraft(title: "t", body: String(repeating: "a", count: 4001))), .body)
        XCTAssertNil(PromptRules.fits(PromptDraft(title: "t", body: String(repeating: "a", count: 4000))))
        XCTAssertEqual(PromptRules.fits(PromptDraft(title: "t", body: "a\u{1}b")), .body)
        XCTAssertNil(PromptRules.fits(PromptDraft(title: "t", body: "a\tb\nc")))
        XCTAssertEqual(PromptRules.fits(PromptDraft(title: "t", body: "b", scope: "relative/dir")), .scope)
        XCTAssertNil(PromptRules.fits(PromptDraft(title: "t", body: "b", scope: "/Users/x/proj")))
        XCTAssertEqual(PromptRules.normalizeBody("a\r\nb\rc"), "a\nb\nc")
    }

    func testExpandVars() {
        let vars = PromptVars(branch: "main", project: "Orrery", cwd: nil)
        let r = PromptRules.expandVars("on {branch} in {project} at {cwd} and {cwd} {x}", vars)
        XCTAssertEqual(r.text, "on main in Orrery at {cwd} and {cwd} {x}")
        XCTAssertEqual(r.missing, ["cwd"])
        XCTAssertEqual(PromptRules.usedVars("{cwd} {branch} {cwd}"), ["cwd", "branch"])
    }

    func testScope() {
        XCTAssertTrue(PromptRules.scopeMatches("all", cwd: nil))
        XCTAssertTrue(PromptRules.scopeMatches("/a/b", cwd: "/a/b"))
        XCTAssertTrue(PromptRules.scopeMatches("/a/b/", cwd: "/a/b/c"))
        XCTAssertFalse(PromptRules.scopeMatches("/a/b", cwd: "/a/bc"))
        XCTAssertFalse(PromptRules.scopeMatches("/a/b", cwd: nil))
    }

    func testFoldSearch() {
        XCTAssertEqual(PromptRules.fold("Đăng Ký"), "dang ky")
        let list = [Prompt(id: "1", title: "Đăng nhập", body: "x"), Prompt(id: "2", title: "Other", body: "y", scope: "/only/here")]
        XCTAssertEqual(PromptRules.visible(list, query: "dang", cwd: "/p").map(\.id), ["1"])
        XCTAssertEqual(PromptRules.visible(list, query: "", cwd: "/only/here/sub").map(\.id), ["1", "2"])
    }

    func testLooksSecret() {
        XCTAssertTrue(PromptRules.looksSecret("use token: abcd1234efgh"))
        XCTAssertTrue(PromptRules.looksSecret("key sk-abcdefgh12345"))
        XCTAssertFalse(PromptRules.looksSecret("Review the diff on {branch} and list risks."))
        XCTAssertFalse(PromptRules.looksSecret("password reset flow"))
    }

    func testStoreLocalCrudAndPersist() async {
        let d = defaults()
        let store = PromptStore(defaults: d)
        let e = await store.save(PromptDraft(title: " Hi ", body: "a\r\nb"))
        XCTAssertNil(e)
        XCTAssertEqual(store.items.first?.title, "Hi")
        XCTAssertEqual(store.items.first?.body, "a\nb")
        let id = store.items[0].id
        let e2 = await store.save(PromptDraft(title: "New", body: "z"), id: id)
        XCTAssertNil(e2)
        let reloaded = PromptStore(defaults: d)
        XCTAssertEqual(reloaded.items.map(\.title), ["New"])
        let bad = await store.save(PromptDraft(title: "", body: "z"))
        XCTAssertEqual(bad, .title)
        let nf = await store.save(PromptDraft(title: "t", body: "z"), id: "nope")
        XCTAssertEqual(nf, .notFound)
        let del = await store.delete(id)
        XCTAssertNil(del)
        XCTAssertTrue(store.items.isEmpty)
    }

    func testStoreMaxItems() async {
        let store = PromptStore(defaults: defaults())
        for i in 0..<PromptRules.maxItems { _ = await store.save(PromptDraft(title: "t\(i)", body: "b")) }
        let e = await store.save(PromptDraft(title: "x", body: "b"))
        XCTAssertEqual(e, .tooMany)
    }

    func testStoreFallsBackWhenNotPorted() async {
        let hub = ChannelHub(channels: FakeChannels())
        let store = PromptStore(defaults: defaults(), hub: hub)
        await store.load()
        XCTAssertEqual(store.source, .local)
        XCTAssertNil(store.channelError)
    }

    func testStoreUsesCoreWhenAvailable() async {
        let fake = FakeChannels(AgentToolsFixtures.replies)
        fake.set("ccm:prompts-set", .object([:]))
        let store = PromptStore(defaults: defaults(), hub: ChannelHub(channels: fake))
        await store.load()
        XCTAssertEqual(store.source, .core)
        XCTAssertEqual(store.items.map(\.id), ["a", "b"])
        let e = await store.save(PromptDraft(title: "t", body: "b"))
        XCTAssertNil(e)
        XCTAssertEqual(fake.called("ccm:prompts-set"), 1)
        XCTAssertEqual(fake.called("ccm:prompts-get"), 2)
    }

    func testPickerWrapAndInsertion() async {
        let store = PromptStore(defaults: defaults())
        for t in ["a", "b", "c"] { _ = await store.save(PromptDraft(title: t, body: "run {branch} {cwd}")) }
        let m = PromptPickerModel(store: store, vars: PromptVars(branch: "dev"))
        m.move(-1)
        XCTAssertEqual(m.selected, 2)
        m.move(1)
        XCTAssertEqual(m.selected, 0)
        let ins = m.insertion()
        XCTAssertEqual(ins?.text, "run dev {cwd}")
        XCTAssertEqual(ins?.missing, ["cwd"])
        m.query = "zzz"
        XCTAssertNil(m.current)
        XCTAssertNil(m.insertion())
    }
}
