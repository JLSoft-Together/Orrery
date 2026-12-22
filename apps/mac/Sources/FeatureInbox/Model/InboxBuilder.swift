import Foundation
import OrreryBridge

public enum InboxCardKind: String, Sendable, Equatable {
    case permission, question, waiting, error, changes

    public var rank: Int {
        switch self {
        case .permission, .question: 0
        case .waiting: 1
        case .error: 2
        case .changes: 3
        }
    }
}

public enum InboxSection: String, Sendable, Equatable, CaseIterable {
    case answer, clash, error, note, done

    public var rank: Int { Self.allCases.firstIndex(of: self) ?? Self.allCases.count }

    static func of(coreGroup: String) -> InboxSection? {
        switch coreGroup {
        case "menu", "permission", "question": .answer
        case "clash": .clash
        case "error": .error
        case "note": .note
        case "done": .done
        default: nil
        }
    }
}

public struct InboxCard: Sendable, Equatable, Identifiable {
    public var id: String
    public var session: SessionRef
    public var kind: InboxCardKind
    public var status: SessionStatus
    public var provider: Provider
    public var message: String?
    public var detail: String?
    public var choices: [AnswerChoice]
    public var questionId: String?
    public var since: String?
    public var canAnswer: Bool
    public var canOpenPane: Bool
    public var diff: GitDiffStat?
    public var canInspect: Bool = false
    public var takesText: Bool = false
    public var section: InboxSection = .answer
}

public struct InboxGroup: Sendable, Equatable, Identifiable {
    public var id: String
    public var machine: MachineInfo
    public var project: String?
    public var branch: String?
    public var sessionTitle: String
    public var cards: [InboxCard]
    public var plan: PlanProgress?
    var sortKey: (Int, String)
}

extension InboxGroup {
    public static func == (a: InboxGroup, b: InboxGroup) -> Bool {
        a.id == b.id && a.machine == b.machine && a.project == b.project && a.branch == b.branch && a.sessionTitle == b.sessionTitle && a.cards == b.cards && a.plan == b.plan
    }
}

public struct InboxMachineInput: Sendable {
    public var info: MachineInfo
    public var state: MonitorState
    public var questions: [String: PendingQuestion]
    public var core: [String: CoreInboxItem]
    public var plans: [String: PlanProgress]

    public init(info: MachineInfo, state: MonitorState, questions: [String: PendingQuestion] = [:], core: [String: CoreInboxItem] = [:], plans: [String: PlanProgress] = [:]) {
        self.info = info
        self.state = state
        self.questions = questions
        self.core = core
        self.plans = plans
    }
}

public enum InboxBuilder {
    public static func build(_ inputs: [InboxMachineInput], dismissed: Set<String> = [], now: Date = Date()) -> [InboxGroup] {
        var groups: [InboxGroup] = []
        for input in inputs {
            for t in input.state.orderedTerminals where !SnoozeRules.isSnoozed(t, in: input.state.snoozes, now: now) {
                guard let card = card(t, input: input, now: now), !dismissed.contains(card.id) else { continue }
                groups.append(InboxGroup(
                    id: "\(input.info.id)/\(t.id)", machine: input.info,
                    project: Format.lastPathComponent(t.cwd), branch: t.gitBranch, sessionTitle: t.displayName,
                    cards: [card], plan: input.plans[t.id], sortKey: (card.section.rank * 10 + card.kind.rank, t.lastActivityAt ?? "")
                ))
            }
        }
        return groups.sorted { a, b in
            a.sortKey.0 != b.sortKey.0 ? a.sortKey.0 < b.sortKey.0 : (a.sortKey.1, a.id) > (b.sortKey.1, b.id)
        }
    }

    static func liveIds(_ inputs: [InboxMachineInput], now: Date) -> Set<String> {
        var ids: Set<String> = []
        for input in inputs {
            for t in input.state.orderedTerminals {
                if let c = card(t, input: input, now: now) { ids.insert(c.id) }
            }
        }
        return ids
    }

    static func waitingMessage(_ waitingFor: String?, core: CoreInboxItem?) -> String? {
        if let w = waitingFor, !w.isEmpty { return w }
        guard let q = core?.question, !q.isEmpty else { return waitingFor }
        return q
    }

    static func card(_ t: TerminalSession, input: InboxMachineInput, now: Date) -> InboxCard? {
        let stamp = t.statusSince ?? t.lastActivityAt ?? ""
        let ref = SessionRef(machine: input.info.id, id: t.id)
        let main = input.state.agents(of: t.id).first { $0.role == .main }
        let provider = t.provider ?? main?.provider ?? .claude
        let since = t.statusSince ?? t.lastActivityAt
        var c = InboxCard(
            id: "", session: ref, kind: .waiting, status: t.status, provider: provider, message: nil, detail: nil,
            choices: [], questionId: nil, since: since, canAnswer: input.info.canAnswer && provider != .unknown, canOpenPane: input.info.canOpenPane, diff: nil
        )
        switch t.status {
        case .waiting:
            if let q = input.questions[t.id] {
                c.kind = q.kind == .permission ? .permission : .question
                c.message = q.prompt
                c.detail = q.detail
                c.choices = provider == .unknown ? [] : q.choices
                c.questionId = q.id
                c.takesText = c.kind == .question && c.choices.isEmpty && c.canAnswer && ref.isLocal && input.core[t.id]?.paneKey != nil
                c.id = "\(input.info.id)/\(t.id)/q/\(q.id)"
            } else {
                c.kind = .waiting
                c.message = Self.waitingMessage(t.waitingFor, core: input.core[t.id])
                c.section = input.core[t.id].flatMap { InboxSection.of(coreGroup: $0.group) } ?? .answer
                c.id = "\(input.info.id)/\(t.id)/w/\(stamp)"
            }
        case .error:
            c.kind = .error
            c.section = .error
            c.id = "\(input.info.id)/\(t.id)/e/\(stamp)"
        case .idle, .done:
            guard let diff = t.diff, diff.files > 0 else { return nil }
            c.kind = .changes
            c.section = .done
            c.diff = diff
            c.canInspect = input.info.isLocal && t.cwd != nil
            c.id = "\(input.info.id)/\(t.id)/c/\(stamp)/\(diff.files)/\(diff.insertions)/\(diff.deletions)"
        default:
            return nil
        }
        return c
    }
}
