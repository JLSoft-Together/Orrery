import Foundation

extension SampleData {
    static let tools = ["Read", "Grep", "Edit", "Bash", "Write", "Glob"]
    static let files = ["src/rail/fold.rs", "src/rail/prefs.rs", "Sources/OrreryUI/Kit/ListRow.swift", "apps/web/src/main.ts", "README.md", "Package.swift"]

    public static func spans(for snapshot: MonitorSnapshot, perAgent: Int = 8, now: Date = Date()) -> [ToolSpan] {
        var out: [ToolSpan] = []
        for (ai, agent) in snapshot.agents.enumerated() {
            let base = Double(perAgent * 40 + ai * 7)
            for i in 0..<perAgent {
                let tool = tools[(ai + i) % tools.count]
                let start = base - Double(i * 35)
                let open = i == perAgent - 1 && agent.status == .working
                let fileTool = tool == "Read" || tool == "Edit" || tool == "Write"
                out.append(ToolSpan(
                    id: "\(agent.id)#\(i)", terminalId: agent.terminalId, agentId: agent.id, tool: tool,
                    start: iso(start, now: now), end: open ? nil : iso(max(start - 12 - Double((ai + i) % 9), 0), now: now),
                    outcome: open ? nil : ((ai + i) % 11 == 0 ? .error : .ok),
                    path: fileTool ? files[(ai * 3 + i) % files.count] : nil,
                    access: fileTool ? (tool == "Read" ? .read : .edit) : nil
                ))
            }
        }
        return out
    }

    public static func usage(for snapshot: MonitorSnapshot, now: Date = Date()) -> UsageSnapshot {
        let day = DateFormatter.usageDay.string(from: now)
        let older = DateFormatter.usageDay.string(from: now.addingTimeInterval(-3 * 86_400))
        var buckets: [UsageBucket] = []
        let paths = Array(Set(snapshot.terminals.compactMap(\.cwd))).sorted()
        for (i, path) in paths.enumerated() {
            let project = UsageSnapshot.projectKey(path)
            for (d, model) in [(day, "claude-opus-5-5"), (older, "claude-sonnet-5")] {
                let n = (i + 1) * (d == day ? 7 : 3)
                buckets.append(UsageBucket(
                    key: "\(d)|\(model)|\(project)", day: d, model: model, project: project, messages: n,
                    input: n * 1_400, output: n * 260, cacheWrite5m: n * 90, cacheRead: n * 5_200
                ))
            }
        }
        return UsageSnapshot(buckets: buckets, scan: UsageScan(state: .ready, filesDone: paths.count, filesTotal: paths.count))
    }

    public static func scaled(sessions: Int, agents: Int, now: Date = Date()) -> MonitorSnapshot {
        let projects = ["orrery", "photo-app", "api-server", "landing", "docs", "android-ads"]
        let statuses: [SessionStatus] = [.working, .working, .waiting, .idle, .error, .done]
        var terminals: [TerminalSession] = []
        var list: [Agent] = []
        for s in 0..<sessions {
            let project = projects[s % projects.count]
            let status = statuses[s % statuses.count]
            var t = term("x\(s)", "Session \(s) \(project)", "/Users/dev/work/\(project)", s % 3 == 0 ? "main" : "feat/s\(s)", status, Double(30 + s * 47),
                         provider: s % 4 == 3 ? .codex : .claude, waiting: status == .waiting ? "permission prompt" : nil, now: now)
            t.startedAt = iso(Double(3_600 + s * 60), now: now)
            if s % 5 == 2 { t.diff = GitDiffStat(files: s % 7 + 1, insertions: s * 3, deletions: s) }
            terminals.append(t)
            var main = Agent(id: "x\(s):main", terminalId: t.id, role: .main, name: t.title, type: "main", model: s % 4 == 3 ? "gpt-5" : "claude-opus-5-5", status: status)
            main.startedAt = t.startedAt
            main.contextPct = Double((s * 13) % 100)
            list.append(main)
            for a in 0..<max(agents - 1, 0) {
                let sub = statuses[(s + a) % statuses.count]
                var agent = Agent(
                    id: "x\(s):a\(a)", parentId: a > 2 ? "x\(s):a\(a - 3)" : main.id, terminalId: t.id, role: .subagent,
                    name: "agent-\(a)", type: ["Explore", "Plan", "code-reviewer"][a % 3], description: "Task \(a) for \(project)",
                    model: "claude-haiku-5", status: sub == .waiting ? .working : sub, currentTool: sub == .working ? "Grep" : nil
                )
                agent.startedAt = iso(Double(1_800 - a * 120), now: now)
                if sub == .done || sub == .error { agent.completedAt = iso(Double(900 - a * 60), now: now) }
                list.append(agent)
            }
        }
        var snap = MonitorSnapshot(terminals: terminals, agents: list, limits: PlanLimits(fiveHour: LimitWindow(usedPct: 55, resetsAt: iso(-7_200, now: now)), updatedAt: iso(60, now: now)))
        snap.usage = usage(for: snap, now: now)
        return snap
    }
}

extension DateFormatter {
    public static let usageDay: DateFormatter = {
        let f = DateFormatter()
        f.locale = Locale(identifier: "en_US_POSIX")
        f.dateFormat = "yyyy-MM-dd"
        return f
    }()
}
