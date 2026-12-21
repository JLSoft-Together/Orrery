import Foundation
import OrreryBridge

public enum ChatItemKind: Sendable, Equatable {
    case prompt(String)
    case tool(name: String, detail: String?, failed: Bool)
    case tools([String])
    case agent(name: String, status: SessionStatus)
    case note(String)
    case needsYou(String)
    case plan(PlanCardModel)
    case changedFiles(ChangedFilesModel)
}

public struct ChatItem: Sendable, Equatable, Identifiable {
    public var id: String
    public var kind: ChatItemKind
}

public enum ChatTimeline {
    public static let maxItems = 300

    public static func build(session: TerminalSession?, agents: [Agent], activity: [ActivityEvent], turns: [ChatTurnCards]) -> [ChatItem] {
        inserting(turns, into: build(session: session, agents: agents, activity: activity))
    }

    public static func build(session: TerminalSession?, agents: [Agent], activity: [ActivityEvent]) -> [ChatItem] {
        var items: [ChatItem] = []
        for e in activity.suffix(maxItems) {
            guard let next = item(e) else { continue }
            if case .tool(let name, nil, false) = next.kind, let last = items.last {
                if case .tool(let prev, nil, false) = last.kind {
                    items[items.count - 1] = ChatItem(id: last.id, kind: .tools([prev, name]))
                    continue
                }
                if case .tools(let names) = last.kind {
                    items[items.count - 1] = ChatItem(id: last.id, kind: .tools(names + [name]))
                    continue
                }
            }
            items.append(next)
        }
        if items.isEmpty, let session {
            items.append(ChatItem(id: "title", kind: .prompt(session.displayName)))
            for a in agents where a.role == .subagent {
                items.append(ChatItem(id: "agent:\(a.id)", kind: .agent(name: a.description ?? a.name ?? a.type ?? a.id, status: a.status)))
            }
            if let main = agents.first(where: { $0.role == .main }), let tool = main.currentTool {
                items.append(ChatItem(id: "tool:current", kind: .tool(name: tool, detail: main.currentToolSummary, failed: false)))
            }
        }
        if let session, session.status == .waiting {
            items.append(ChatItem(id: "needs:\(session.id)", kind: .needsYou(session.waitingFor ?? "")))
        }
        return items
    }

    static func item(_ e: ActivityEvent) -> ChatItem? {
        let d = e.data
        let kind: ChatItemKind?
        switch e.kind {
        case "terminal.started", "launch.started": kind = d?.title.map { .prompt($0) }
        case "tool.started": kind = .tool(name: d?.tool ?? "?", detail: d?.path ?? d?.description, failed: false)
        case "tool.failed": kind = .tool(name: d?.tool ?? "?", detail: d?.error ?? d?.path, failed: true)
        case "agent.started": kind = .agent(name: d?.description ?? d?.agentType ?? "agent", status: .working)
        case "agent.completed": kind = .agent(name: d?.description ?? d?.agentType ?? "agent", status: .done)
        case "agent.failed", "agent.cancelled": kind = .agent(name: d?.description ?? d?.agentType ?? "agent", status: .error)
        case "terminal.compacted", "terminal.renamed", "turn.completed", "turn.failed": kind = .note(e.kind)
        default: kind = nil
        }
        return kind.map { ChatItem(id: e.id, kind: $0) }
    }
}
