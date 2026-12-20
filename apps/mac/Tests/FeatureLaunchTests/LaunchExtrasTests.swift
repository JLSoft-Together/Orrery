import XCTest
import OrreryBridge
@testable import FeatureLaunch

@MainActor
final class LaunchExtrasTests: XCTestCase {
    func defaults() -> UserDefaults { UserDefaults(suiteName: "launchx-\(UUID().uuidString)")! }

    func machines() -> [LaunchMachine] {
        let local = MachineInfo(id: MachineInfo.localId, name: "Local Mac", link: .local, reach: .online)
        let projects = ["/w/a", "/w/b", "/w/c"].map { LaunchProject(path: $0, name: String($0.dropFirst(3))) }
        return [LaunchMachine(info: local, sessionCount: 1, projects: projects)]
    }

    func template(_ id: String = "t1", agent: String = "claude") -> LaunchTemplate {
        LaunchTemplate(id: id, name: "Fast", agent: agent, model: "opus", permissionMode: agent == "claude" ? "plan" : "read-only", effort: agent == "claude" ? "high" : nil)
    }

    func testCleanDropsBadFieldsAndCaps() {
        var t = template()
        t.name = "  " + String(repeating: "n", count: 50)
        t.model = "bad model"
        t.permissionMode = "nope"
        t.effort = "extreme"
        let c = LaunchTemplates.clean(t)
        XCTAssertEqual(c?.name.count, LaunchTemplates.nameMax)
        XCTAssertNil(c?.model)
        XCTAssertNil(c?.permissionMode)
        XCTAssertNil(c?.effort)
        t.agent = "shell"
        XCTAssertNil(LaunchTemplates.clean(t))
        t.agent = "codex"
        t.effort = "high"
        XCTAssertNil(LaunchTemplates.clean(t)?.effort)
        t.name = " "
        XCTAssertNil(LaunchTemplates.clean(t))
    }

    func testCleanListDedupesAndCapsAtTwelve() {
        let list = (0..<20).map { template("id\($0 % 15)") }
        let c = LaunchTemplates.clean(list)
        XCTAssertEqual(c.count, LaunchTemplates.max)
        XCTAssertEqual(Set(c.map(\.id)).count, c.count)
    }

    func testCommandAndPreview() {
        XCTAssertEqual(template().command, "claude --model opus --permission-mode plan --effort high")
        XCTAssertEqual(template("c", agent: "codex").command, "codex -m opus -s read-only")
        XCTAssertTrue(AgentCommand.isSafe(template().command!))
        XCTAssertEqual(LaunchTemplate(id: "x", name: "n", agent: "claude").command, "claude")
    }

    func testModelIdRules() {
        XCTAssertTrue(LaunchTemplates.isModelId("claude-opus-4.5_x"))
        XCTAssertFalse(LaunchTemplates.isModelId("-bad"))
        XCTAssertFalse(LaunchTemplates.isModelId("a b"))
        XCTAssertFalse(LaunchTemplates.isModelId("a:b"))
        XCTAssertFalse(LaunchTemplates.isModelId(String(repeating: "a", count: 65)))
        XCTAssertFalse(LaunchTemplates.isModelId(""))
    }

    func testJsonRoundTripSkipsGarbage() {
        let json = LaunchTemplates.encode([template(), template("t2", agent: "codex")])
        XCTAssertEqual(LaunchTemplates.decode(json).map(\.id), ["t1", "t2"])
        XCTAssertEqual(LaunchTemplates.decode("not json"), [])
        XCTAssertEqual(LaunchTemplates.decode(#"[{"id":"x"},{"id":"ok","name":"N","agent":"claude"}]"#).map(\.id), ["ok"])
        XCTAssertEqual(LaunchTemplates.decode(nil), [])
    }

    func testStorePersistsSavesAndDeletes() {
        let d = defaults()
        let s = LaunchTemplateStore(defaults: d)
        XCTAssertTrue(s.save(template()))
        XCTAssertFalse(s.save(LaunchTemplate(id: "bad", name: " ", agent: "claude")))
        XCTAssertEqual(LaunchTemplateStore(defaults: d).list.map(\.id), ["t1"])
        var edited = template()
        edited.name = "Slow"
        XCTAssertTrue(s.save(edited))
        XCTAssertEqual(s.list.count, 1)
        XCTAssertEqual(s.list[0].name, "Slow")
        s.delete("t1")
        XCTAssertTrue(LaunchTemplateStore(defaults: d).list.isEmpty)
    }

    func testStoreRefusesBeyondMax() {
        let s = LaunchTemplateStore(defaults: defaults())
        for i in 0..<LaunchTemplates.max { XCTAssertTrue(s.save(template("i\(i)"))) }
        XCTAssertTrue(s.isFull)
        XCTAssertFalse(s.save(template("extra")))
        XCTAssertTrue(s.save(template("i3")))
    }

    func testSoonWindowIsThirtyMinutes() {
        let now = Date(timeIntervalSince1970: 1_000_000)
        func limits(_ secs: TimeInterval) -> PlanLimits {
            PlanLimits(fiveHour: LimitWindow(usedPct: 90, forecast: LimitForecast(pctPerHour: 10, fullAt: ISO8601DateFormatter().string(from: now.addingTimeInterval(secs)))))
        }
        XCTAssertEqual(LaunchLimits.soon(agent: .claude, claude: limits(600), codex: nil, now: now)?.minutes, 10)
        XCTAssertNil(LaunchLimits.soon(agent: .claude, claude: limits(3600), codex: nil, now: now))
        XCTAssertNil(LaunchLimits.soon(agent: .claude, claude: limits(-60), codex: nil, now: now))
        XCTAssertNil(LaunchLimits.soon(agent: .codex, claude: limits(600), codex: nil, now: now))
        XCTAssertNil(LaunchLimits.soon(agent: .shell, claude: limits(600), codex: limits(600), now: now))
        XCTAssertEqual(LaunchLimits.soon(agent: .codex, claude: nil, codex: limits(60), now: now)?.minutes, 1)
    }

    func testRecentTouchDedupesAndCaps() {
        var list: [String] = []
        for i in 0..<12 { list = LaunchRecent.touch(list, path: "/p\(i)") }
        XCTAssertEqual(list.count, LaunchRecent.max)
        XCTAssertEqual(list.first, "/p11")
        list = LaunchRecent.touch(list, path: "/p5")
        XCTAssertEqual(list.first, "/p5")
        XCTAssertEqual(list.filter { $0 == "/p5" }.count, 1)
        XCTAssertEqual(LaunchRecent.visible(["/a", "/b"], known: ["/b"]), ["/b"])
    }

    func testModelRemembersRecentAndShowsKnownOnly() {
        let d = defaults()
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: d)
        m.projectPath = "/w/b"
        let r = m.request()
        XCTAssertEqual(r?.project, "/w/b")
        XCTAssertNil(d.stringArray(forKey: LaunchRecent.key))
        LaunchRecent.record("/w/b", defaults: d)
        LaunchRecent.record("/w/c", defaults: d)
        XCTAssertEqual(NewSessionModel(machines: machines(), defaults: d).recent.map(\.path), ["/w/c", "/w/b"])
        d.set(["/gone", "/w/a"], forKey: LaunchRecent.key)
        XCTAssertEqual(NewSessionModel(machines: machines(), defaults: d).recent.map(\.path), ["/w/a"])
    }

    func testModelTemplateFlowDrivesRequestCommand() {
        let m = NewSessionModel(machines: machines(), preferredProject: "/w/a", defaults: defaults())
        m.newDraft()
        m.draft?.name = "Plan"
        m.draft?.permissionMode = "plan"
        m.draft?.effort = "max"
        XCTAssertTrue(m.saveDraft())
        XCTAssertNil(m.draft)
        XCTAssertEqual(m.agentTemplates.count, 1)
        XCTAssertEqual(m.selectedTemplate?.name, "Plan")
        XCTAssertEqual(m.request()?.command, "claude --permission-mode plan --effort max")
        m.agent = .codex
        XCTAssertNil(m.selectedTemplate)
        XCTAssertTrue(m.agentTemplates.isEmpty)
        XCTAssertEqual(m.request()?.template, nil)
        m.agent = .claude
        m.toggleTemplate(m.agentTemplates[0])
        XCTAssertEqual(m.selectedTemplateId, m.agentTemplates[0].id)
        m.toggleTemplate(m.agentTemplates[0])
        XCTAssertNil(m.selectedTemplateId)
    }

    func testDraftRejectsBlankNameAndDeletes() {
        let m = NewSessionModel(machines: machines(), defaults: defaults())
        m.newDraft()
        XCTAssertFalse(m.saveDraft())
        XCTAssertNotNil(m.draft)
        m.draft?.name = "N"
        XCTAssertTrue(m.saveDraft())
        let t = m.agentTemplates[0]
        m.edit(t)
        m.deleteDraft()
        XCTAssertTrue(m.templates.list.isEmpty)
        XCTAssertNil(m.selectedTemplate)
    }

    func testWarnBannerFeedsFromModelLimits() {
        let now = Date(timeIntervalSince1970: 2_000_000)
        let limits = PlanLimits(fiveHour: LimitWindow(usedPct: 95, forecast: LimitForecast(pctPerHour: 20, fullAt: ISO8601DateFormatter().string(from: now.addingTimeInterval(900)))))
        let m = NewSessionModel(machines: machines(), defaults: defaults(), claudeLimits: limits, now: now)
        XCTAssertEqual(m.soon?.minutes, 15)
        m.agent = .codex
        XCTAssertNil(m.soon)
    }

    func testPermissionListIsValidAndMigratesManual() {
        let list = LaunchTemplates.permissions("claude")
        XCTAssertEqual(Set(list), ["default", "plan", "acceptEdits", "dontAsk", "auto"])
        XCTAssertFalse(list.contains("manual"))
        XCTAssertFalse(list.contains("bypassPermissions"))
        let old = LaunchTemplates.decode(#"[{"id":"a","name":"N","agent":"claude","permissionMode":"manual","prompt":"secret"}]"#)
        XCTAssertEqual(old.first?.permissionMode, "default")
        XCTAssertEqual(old.first?.command, "claude --permission-mode default")
        XCTAssertFalse(LaunchTemplates.encode(old).contains("secret"))
    }

    func testTemplateKeepsSheetModelUnlessItForcesOne() {
        let free = LaunchTemplate(id: "f", name: "F", agent: "claude", permissionMode: "plan")
        let forced = LaunchTemplate(id: "g", name: "G", agent: "claude", model: "haiku", permissionMode: "plan")
        let sheet = LaunchModel("opus")
        XCTAssertEqual(LaunchRequest(machine: "m", cwd: nil, agent: .claude, model: sheet, template: free).command, "claude --model opus --permission-mode plan")
        XCTAssertEqual(LaunchRequest(machine: "m", cwd: nil, agent: .claude, model: sheet, template: forced).command, "claude --model haiku --permission-mode plan")
        XCTAssertEqual(LaunchRequest(machine: "m", cwd: nil, agent: .claude, model: .cliDefault, template: free).command, "claude --permission-mode plan")
    }

    func testSharedStoreAndRecentOnlyAfterLaunch() {
        let d = defaults()
        let store = LaunchTemplateStore(defaults: d)
        let a = NewSessionModel(machines: machines(), defaults: d, templates: store)
        let b = NewSessionModel(machines: machines(), defaults: d, templates: store)
        a.newDraft()
        a.draft?.name = "Shared"
        XCTAssertTrue(a.saveDraft())
        XCTAssertEqual(b.agentTemplates.map(\.name), ["Shared"])
        _ = a.request()
        XCTAssertNil(d.stringArray(forKey: LaunchRecent.key))
    }
}
