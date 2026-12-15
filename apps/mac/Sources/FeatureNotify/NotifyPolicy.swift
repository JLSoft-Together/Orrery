import Foundation
import OrreryBridge

public enum NotifyKind: String, Sendable, Equatable {
    case waiting, error, done
}

public struct NotifyEvent: Sendable, Equatable {
    public var session: SessionRef
    public var project: String
    public var title: String
    public var kind: NotifyKind
    public var detail: String?

    public init(session: SessionRef, project: String, title: String, kind: NotifyKind, detail: String? = nil) {
        self.session = session
        self.project = project
        self.title = title
        self.kind = kind
        self.detail = detail
    }
}

public struct NotifyInput: Sendable {
    public var session: SessionRef
    public var project: String
    public var terminal: TerminalSession

    public init(session: SessionRef, project: String, terminal: TerminalSession) {
        self.session = session
        self.project = project
        self.terminal = terminal
    }
}

public struct NotifyTracker: Sendable {
    private var last: [SessionRef: SessionStatus] = [:]
    private var primed = false

    public init() {}

    public mutating func events(_ inputs: [NotifyInput]) -> [NotifyEvent] {
        var out: [NotifyEvent] = []
        var next: [SessionRef: SessionStatus] = [:]
        for i in inputs {
            let now = i.terminal.status
            next[i.session] = now
            let before = last[i.session]
            guard primed, before != now, let kind = Self.kind(before, now, i.terminal) else { continue }
            out.append(NotifyEvent(session: i.session, project: i.project, title: i.terminal.displayName, kind: kind, detail: kind == .waiting ? i.terminal.waitingFor : nil))
        }
        last = next
        primed = true
        return out
    }

    static func kind(_ before: SessionStatus?, _ now: SessionStatus, _ t: TerminalSession) -> NotifyKind? {
        switch now {
        case .waiting: .waiting
        case .error: .error
        case .done, .idle: before == .working && (t.diff?.files ?? 0) > 0 ? .done : nil
        default: nil
        }
    }
}

public enum NotifyDecision: Sendable, Equatable {
    case deliver(NotifyEvent, coalesced: Int)
    case hold
}

public struct NotifyPolicy: Sendable {
    public var perProject: Int
    public var window: TimeInterval
    private var sent: [String: [Date]] = [:]
    private var held: [String: Int] = [:]

    public init(perProject: Int = 3, window: TimeInterval = 60) {
        self.perProject = perProject
        self.window = window
    }

    public mutating func decide(_ e: NotifyEvent, now: Date = Date()) -> NotifyDecision {
        let recent = (sent[e.project] ?? []).filter { now.timeIntervalSince($0) < window }
        guard recent.count < perProject else {
            sent[e.project] = recent
            held[e.project, default: 0] += 1
            return .hold
        }
        sent[e.project] = recent + [now]
        let coalesced = held.removeValue(forKey: e.project) ?? 0
        return .deliver(e, coalesced: coalesced)
    }

    public func heldCount(_ project: String) -> Int { held[project] ?? 0 }
}
