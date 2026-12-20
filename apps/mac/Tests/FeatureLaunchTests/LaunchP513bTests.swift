import XCTest
import OrreryBridge
@testable import FeatureLaunch

@MainActor
final class LaunchP513bTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "p513b-\(UUID().uuidString)")! }

    func machines() -> [LaunchMachine] {
        let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        let projects = ["/w/a", "/w/b"].map { LaunchProject(path: $0, name: String($0.dropFirst(3))) }
        return [LaunchMachine(info: local, sessionCount: 1, projects: projects)]
    }

    func item(_ n: Int, cwd: String = "/w/a") -> LaunchResumeItem {
        LaunchResumeItem(id: "s\(n)", title: "S\(n)", cwd: cwd, started: nil, command: "claude --resume s\(n)")
    }

    func testBelongsMatchesProjectAndChildrenOnly() {
        XCTAssertTrue(LaunchResume.belongs("/w/a", to: "/w/a"))
        XCTAssertTrue(LaunchResume.belongs("/w/a/", to: "/w/a"))
        XCTAssertTrue(LaunchResume.belongs("/w/a/sub", to: "/w/a/"))
        XCTAssertFalse(LaunchResume.belongs("/w/ab", to: "/w/a"))
    }

    func testResumeViewPagesAtEightThenExpands() {
        let list = LaunchResumeList(items: (0..<20).map { item($0) }, loaded: true)
        let first = LaunchResume.view(list, expanded: false)
        XCTAssertEqual(first.rows.count, LaunchResume.pageSize)
        XCTAssertEqual(first.more, 12)
        let all = LaunchResume.view(list, expanded: true)
        XCTAssertEqual(all.rows.count, 20)
        XCTAssertEqual(all.more, 0)
        XCTAssertTrue(LaunchResume.view(.none, expanded: false).isHidden)
        XCTAssertFalse(LaunchResume.view(LaunchResumeList(items: [], loaded: false), expanded: false).isHidden)
    }

    func testResumeRequestOpensTheSessionCommandWithoutPrompt() {
        let hooks = LaunchHooks(resume: { p in LaunchResumeList(items: [self.item(1, cwd: p)], loaded: true) })
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: defaults(), hooks: hooks)
        XCTAssertEqual(m.resumeView.rows.map(\.id), ["s1"])
        let r = m.resumeRequest(m.resumeView.rows[0])
        XCTAssertEqual(r?.command, "claude --resume s1")
        XCTAssertEqual(r?.cwd, "/w/a")
        XCTAssertEqual(r?.project, "/w/a")
        m.projectPath = "/w/b"
        XCTAssertEqual(m.resumeView.rows.first?.cwd, "/w/b")
        XCTAssertFalse(m.resumeExpanded)
    }

    func testQuickRowsFollowMachineAndRepo() {
        let ctx = LaunchQuickContext(local: true, hasProject: true, isRepo: true)
        let kinds = LaunchQuick.rows(ctx).map(\.kind)
        XCTAssertEqual(kinds, [.devUrl, .browser, .files, .changes, .log, .browse, .home])
        XCTAssertFalse(LaunchQuick.rows(LaunchQuickContext(local: true, hasProject: true, isRepo: false)).map(\.kind).contains(.changes))
        let remote = LaunchQuick.rows(LaunchQuickContext(local: false, hasProject: true, isRepo: true))
        XCTAssertEqual(remote.first { $0.kind == .home }?.reason, "launch.q.remote")
        XCTAssertFalse(LaunchQuick.rows(ctx).first { $0.kind == .devUrl }!.enabled)
        XCTAssertEqual(LaunchQuick.action(.changes, project: "/w/a"), .changes(repo: "/w/a"))
        XCTAssertNil(LaunchQuick.action(.devUrl, project: "/w/a"))
        XCTAssertEqual(LaunchQuick.action(.files, project: nil), .files(root: nil))
    }

    func testModelQuickActionNeedsEnabledRow() {
        let hooks = LaunchHooks(isRepo: { $0 == "/w/a" })
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: defaults(), hooks: hooks)
        XCTAssertEqual(m.quickAction(.log), .log(repo: "/w/a"))
        XCTAssertNil(m.quickAction(.devUrl))
        m.projectPath = "/w/b"
        XCTAssertNil(m.quickAction(.changes))
        XCTAssertEqual(m.quickAction(.home), .home)
    }

    func testProjectDefaultsRecordAndApplyPerProject() {
        let d = defaults()
        let store = LaunchTemplateStore(defaults: d)
        store.save(LaunchTemplate(id: "t1", name: "Plan", agent: "codex", permissionMode: "read-only"))
        let a = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: d, templates: store)
        a.agent = .codex
        a.model = LaunchModel("gpt-5")
        a.toggleTemplate(store.list[0])
        LaunchProjectDefaults.record(a.request()!, defaults: d)
        d.removeObject(forKey: Prefs.launchAgent)
        d.removeObject(forKey: Prefs.launchModel(.codex))

        let b = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: d, templates: store)
        XCTAssertEqual(b.agent, .codex)
        XCTAssertEqual(b.model?.cliName, "gpt-5")
        XCTAssertEqual(b.selectedTemplateId, "t1")
        XCTAssertNil(d.string(forKey: Prefs.launchAgent))
        XCTAssertNil(d.string(forKey: Prefs.launchModel(.codex)))

        b.projectPath = "/w/b"
        XCTAssertEqual(b.agent, .codex)
        b.agent = .claude
        b.projectPath = "/w/a"
        XCTAssertEqual(b.agent, .codex)
        XCTAssertEqual(b.selectedTemplateId, "t1")
        XCTAssertEqual(d.string(forKey: Prefs.launchAgent), "claude")
    }

    func testProjectDefaultsDropDeletedTemplateAndKeepMruCap() {
        let d = defaults()
        let r = LaunchRequest(machine: MachineInfo.localId, cwd: "/w/a", agent: .claude, model: LaunchModel("opus"), template: LaunchTemplate(id: "gone", name: "x", agent: "claude"), project: "/w/a")
        LaunchProjectDefaults.record(r, defaults: d)
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: d)
        XCTAssertEqual(m.agent, .claude)
        XCTAssertEqual(m.model?.cliName, "opus")
        XCTAssertNil(m.selectedTemplateId)
        var list: [ProjectDefault] = []
        for i in 0..<70 { list = LaunchProjectDefaults.touch(list, ProjectDefault(path: "/p\(i)", agent: "claude")) }
        XCTAssertEqual(list.count, LaunchProjectDefaults.max)
        XCTAssertEqual(list.first?.path, "/p69")
    }

    func testResumeLaunchDoesNotRewriteProjectDefault() {
        let d = defaults()
        let r = LaunchRequest(machine: MachineInfo.localId, cwd: "/w/a", agent: .claude, project: "/w/a", resume: item(1))
        LaunchProjectDefaults.record(r, defaults: d)
        XCTAssertTrue(LaunchProjectDefaults.load(d).isEmpty)
    }
}
