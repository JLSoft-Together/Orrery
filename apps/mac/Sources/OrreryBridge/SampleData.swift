import Foundation

public enum SampleData {
    public static func iso(_ secondsAgo: TimeInterval, now: Date = Date()) -> String {
        ISO8601DateFormatter().string(from: now.addingTimeInterval(-secondsAgo))
    }

    static func term(_ id: String, _ title: String, _ cwd: String, _ branch: String, _ status: SessionStatus, _ ago: TimeInterval, provider: Provider = .claude, waiting: String? = nil, now: Date) -> TerminalSession {
        TerminalSession(id: id, title: title, cwd: cwd, provider: provider, status: status, waitingFor: waiting, gitBranch: branch, lastActivityAt: iso(ago, now: now))
    }

    static func mains(_ terminals: [TerminalSession], models: [String: String]) -> [Agent] {
        terminals.map { Agent(id: "\($0.id):main", terminalId: $0.id, role: .main, name: $0.title, type: "main", model: models[$0.id], status: $0.status) }
    }

    public static func snapshot(now: Date = Date()) -> MonitorSnapshot {
        let terminals = [
            term("t1", "Fix rail fold state", "/Users/dev/work/orrery", "feat/native-ui", .working, 120, now: now),
            term("t2", "Review SPEC-04", "/Users/dev/work/orrery", "feat/native-ui", .waiting, 540, provider: .codex, waiting: "permission prompt", now: now),
            term("t7", "Palette arrow keys", "/Users/dev/work/orrery-wt/fix-palette-keys", "fix/palette-keys", .working, 30, now: now),
            term("t3", "Release notes", "/Users/dev/work/orrery/.claude/worktrees/release-notes", "release-notes", .idle, 3600, now: now),
        ]
        let models = ["t1": "claude-opus-5-5", "t2": "gpt-5", "t3": "claude-sonnet-5", "t7": "claude-sonnet-5"]
        var agents = mains(terminals, models: models)
        agents.append(Agent(id: "t1:a1", parentId: "t1:main", terminalId: "t1", role: .subagent, name: "Explore", type: "Explore", description: "Map rail prefs", model: "claude-haiku-5", status: .working, currentTool: "Grep"))
        agents.append(Agent(id: "t1:a2", parentId: "t1:main", terminalId: "t1", role: .subagent, name: "code-reviewer", type: "code-reviewer", description: "Review fold diff", model: "claude-sonnet-5", status: .done))
        let activity: [ActivityEvent] = [
            ActivityEvent(id: "e1", at: iso(300, now: now), kind: "terminal.started", terminalId: "t1", data: ActivityData(title: "Fix rail fold state")),
            ActivityEvent(id: "e2", at: iso(280, now: now), kind: "tool.started", terminalId: "t1", data: ActivityData(tool: "Read", path: "src/rail/fold.rs")),
            ActivityEvent(id: "e3", at: iso(260, now: now), kind: "tool.started", terminalId: "t1", data: ActivityData(tool: "Read", path: "src/rail/prefs.rs")),
            ActivityEvent(id: "e4", at: iso(240, now: now), kind: "agent.started", terminalId: "t1", agentId: "t1:a1", data: ActivityData(agentType: "Explore", description: "Map rail prefs")),
            ActivityEvent(id: "e5", at: iso(200, now: now), kind: "tool.started", terminalId: "t1", data: ActivityData(tool: "Edit", path: "src/rail/fold.rs")),
            ActivityEvent(id: "e6", at: iso(150, now: now), kind: "agent.completed", terminalId: "t1", agentId: "t1:a2", data: ActivityData(agentType: "code-reviewer")),
            ActivityEvent(id: "e7", at: iso(540, now: now), kind: "terminal.status", terminalId: "t2", data: ActivityData(waitingFor: "permission prompt")),
        ]
        let limits = PlanLimits(fiveHour: LimitWindow(usedPct: 42, resetsAt: iso(-9_000, now: now)), sevenDay: LimitWindow(usedPct: 18, resetsAt: nil))
        var snap = MonitorSnapshot(terminals: terminals, agents: agents, activity: activity, limits: limits)
        snap.codexLimits = PlanLimits(fiveHour: LimitWindow(usedPct: 78, resetsAt: iso(-3_900, now: now)), sevenDay: nil)
        return snap
    }

    public static func fixtureSnapshot(now: Date = Date()) -> MonitorSnapshot {
        var snap = snapshot(now: now)
        if let i = snap.terminals.firstIndex(where: { $0.id == "t3" }) {
            snap.terminals[i].diff = GitDiffStat(files: 4, insertions: 31, deletions: 9)
        }
        for i in snap.terminals.indices {
            snap.terminals[i].startedAt = iso(Double(1_800 + i * 600), now: now)
            snap.terminals[i].processId = 90_000 + i
        }
        for i in snap.agents.indices {
            snap.agents[i].startedAt = iso(snap.agents[i].role == .main ? Double(1_800 + i * 300) : Double(260 - i * 10), now: now)
            if snap.agents[i].status == .done { snap.agents[i].completedAt = iso(150, now: now) }
        }
        snap.terminals.append(term("t9", "Bump version", "/Users/dev/work/orrery", "main", .done, 5_400, now: now))
        snap.terminals[snap.terminals.count - 1].endedAt = iso(5_400, now: now)
        snap.agents.append(Agent(id: "t9:main", terminalId: "t9", role: .main, name: "Bump version", type: "main", model: "claude-haiku-5", status: .done))
        snap.limits?.updatedAt = iso(90, now: now)
        snap.limits?.fiveHour?.forecast = LimitForecast(pctPerHour: 9, fullAt: iso(-23_000, now: now), beforeReset: false)
        snap.codexLimits?.updatedAt = iso(300, now: now)
        snap.codexLimits?.plan = "plus"
        snap.usage = usage(for: snap, now: now)
        return snap
    }

    public static func localQuestions() -> [String: PendingQuestion] {
        let q = PendingQuestion(
            id: "q-t2", sessionId: "t2", kind: .permission,
            prompt: "Codex wants to run a command in worktree feat/native-ui.",
            detail: "cargo test --locked -j 4 -p core-vm",
            choices: [AnswerChoice(key: "1", label: "Allow"), AnswerChoice(key: "2", label: "Allow and remember"), AnswerChoice(key: "3", label: "Deny")]
        )
        return [q.sessionId: q]
    }

    public static func peers(now: Date = Date()) -> [PeerMachine] {
        var r6 = term("r6", "Add rate limit", "/Users/mini/work/api-server", "main", .idle, 10_800, provider: .codex, now: now)
        r6.diff = GitDiffStat(files: 4, insertions: 86, deletions: 12)
        let mini = [
            term("r4", "Crash on large crop", "/Users/mini/work/photo-app", "fix/crop-crash", .waiting, 240, waiting: "question", now: now),
            term("r5", "iOS build signing", "/Users/mini/work/photo-app", "fix/crop-crash", .error, 1320, now: now),
            r6,
            term("r8", "Pricing page", "/Users/mini/work/landing", "main", .working, 12, now: now),
        ]
        var miniAgents = mains(mini, models: ["r4": "claude-opus-5-5", "r5": "claude-sonnet-5", "r6": "gpt-5", "r8": "claude-haiku-5"])
        miniAgents.append(Agent(id: "r4:a1", parentId: "r4:main", terminalId: "r4", role: .subagent, name: "Plan", type: "Plan", description: "Decode by region", model: "claude-opus-5-5", status: .working, currentTool: "Read"))
        let question = PendingQuestion(
            id: "q-r4", sessionId: "r4", kind: .question,
            prompt: "Max long edge in px when decoding 48MP images?",
            choices: [AnswerChoice(key: "1", label: "4096"), AnswerChoice(key: "2", label: "6000"), AnswerChoice(key: "3", label: "Other")]
        )
        let win = [term("w1", "Docs sweep", "C:/work/docs", "main", .stale, 7200, now: now)]
        return [
            PeerMachine(
                info: MachineInfo(id: "mac-mini", name: "mac-mini", link: .lan, reach: .online, role: .full, lastSeen: iso(5, now: now)),
                state: MonitorState(snapshot: MonitorSnapshot(terminals: mini, agents: miniAgents)),
                questions: [question.sessionId: question]
            ),
            PeerMachine(
                info: MachineInfo(id: "win-pc", name: "win-pc", link: .relay, reach: .offline, role: .chat, lastSeen: iso(7200, now: now)),
                state: MonitorState(snapshot: MonitorSnapshot(terminals: win, agents: mains(win, models: [:])))
            ),
        ]
    }
}
