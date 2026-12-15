import Foundation

public enum SampleData {
    public static func iso(_ secondsAgo: TimeInterval, now: Date = Date()) -> String {
        ISO8601DateFormatter().string(from: now.addingTimeInterval(-secondsAgo))
    }

    public static func snapshot(now: Date = Date()) -> MonitorSnapshot {
        func t(_ id: String, _ title: String, _ cwd: String, _ branch: String, _ status: SessionStatus, _ ago: TimeInterval, provider: Provider = .claude, waiting: String? = nil) -> TerminalSession {
            TerminalSession(id: id, title: title, cwd: cwd, provider: provider, status: status, waitingFor: waiting, gitBranch: branch, lastActivityAt: iso(ago, now: now))
        }
        let terminals = [
            t("t1", "Fix rail fold state", "/Users/dev/work/orrery", "feat/native-ui", .working, 120),
            t("t2", "Review PR 412", "/Users/dev/work/orrery", "feat/native-ui", .waiting, 540, provider: .codex, waiting: "permission prompt"),
            t("t3", "Release notes", "/Users/dev/work/orrery", "master", .idle, 3600),
            t("t4", "Crash on large crop", "/Users/dev/work/photo-app", "fix/crop-crash", .waiting, 240, waiting: "question"),
            t("t5", "Build failing", "/Users/dev/work/photo-app", "fix/crop-crash", .error, 1320),
            t("t6", "API cleanup", "/Users/dev/work/api-server", "main", .idle, 7200, provider: .codex),
        ]
        var agents: [Agent] = []
        let models = ["t1": "claude-opus-5-5", "t2": "gpt-5", "t3": "claude-sonnet-5", "t4": "claude-opus-5-5", "t5": "claude-sonnet-5", "t6": "gpt-5"]
        for term in terminals {
            agents.append(Agent(id: "\(term.id):main", terminalId: term.id, role: .main, name: term.title, type: "main", model: models[term.id], status: term.status))
        }
        agents.append(Agent(id: "t1:a1", parentId: "t1:main", terminalId: "t1", role: .subagent, name: "Explore", type: "Explore", description: "Map rail prefs", model: "claude-haiku-5", status: .working, currentTool: "Grep"))
        agents.append(Agent(id: "t1:a2", parentId: "t1:main", terminalId: "t1", role: .subagent, name: "code-reviewer", type: "code-reviewer", description: "Review fold diff", model: "claude-sonnet-5", status: .done))
        agents.append(Agent(id: "t4:a1", parentId: "t4:main", terminalId: "t4", role: .subagent, name: "Plan", type: "Plan", description: "Decode by region", model: "claude-opus-5-5", status: .working, currentTool: "Read"))
        let activity: [ActivityEvent] = [
            ActivityEvent(id: "e1", at: iso(300, now: now), kind: "terminal.started", terminalId: "t1", data: ActivityData(title: "Fix rail fold state")),
            ActivityEvent(id: "e2", at: iso(280, now: now), kind: "tool.started", terminalId: "t1", data: ActivityData(tool: "Read", path: "src/rail/fold.rs")),
            ActivityEvent(id: "e3", at: iso(260, now: now), kind: "tool.started", terminalId: "t1", data: ActivityData(tool: "Read", path: "src/rail/prefs.rs")),
            ActivityEvent(id: "e4", at: iso(240, now: now), kind: "agent.started", terminalId: "t1", agentId: "t1:a1", data: ActivityData(agentType: "Explore", description: "Map rail prefs")),
            ActivityEvent(id: "e5", at: iso(200, now: now), kind: "tool.started", terminalId: "t1", data: ActivityData(tool: "Edit", path: "src/rail/fold.rs")),
            ActivityEvent(id: "e6", at: iso(150, now: now), kind: "agent.completed", terminalId: "t1", agentId: "t1:a2", data: ActivityData(agentType: "code-reviewer")),
            ActivityEvent(id: "e7", at: iso(120, now: now), kind: "terminal.status", terminalId: "t1", data: ActivityData(waitingFor: "permission prompt")),
            ActivityEvent(id: "e8", at: iso(240, now: now), kind: "terminal.status", terminalId: "t4", data: ActivityData(waitingFor: "question")),
        ]
        let limits = PlanLimits(fiveHour: LimitWindow(usedPct: 42, resetsAt: iso(-9_000, now: now)), sevenDay: LimitWindow(usedPct: 18, resetsAt: nil))
        var snap = MonitorSnapshot(terminals: terminals, agents: agents, activity: activity, limits: limits)
        snap.codexLimits = PlanLimits(fiveHour: LimitWindow(usedPct: 78, resetsAt: iso(-3_900, now: now)), sevenDay: nil)
        return snap
    }
}
