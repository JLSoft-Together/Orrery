import Foundation
import OrreryBridge

public enum NotifyKind: String, Sendable, Equatable {
    case waiting, error, done, security

    public var bypassesLimit: Bool { self == .security }

    public var levelKind: String {
        switch self {
        case .waiting: "waiting"
        case .security: "security"
        case .error: "error"
        case .done: "done"
        }
    }
}

public struct NotifyEvent: Sendable, Equatable {
    public var session: SessionRef
    public var project: String
    public var title: String
    public var kind: NotifyKind
    public var detail: String?
    public var external: Bool

    public init(session: SessionRef, project: String, title: String, kind: NotifyKind, detail: String? = nil, external: Bool = false) {
        self.session = session
        self.project = project
        self.title = title
        self.kind = kind
        self.detail = detail
        self.external = external
    }
}

public struct NotifyInput: Sendable {
    public var session: SessionRef
    public var project: String
    public var terminal: TerminalSession
    public var permission: Bool
    public var external: Bool

    public init(session: SessionRef, project: String, terminal: TerminalSession, permission: Bool = false, external: Bool = false) {
        self.session = session
        self.project = project
        self.terminal = terminal
        self.permission = permission
        self.external = external
    }

    public var isPermissionPrompt: Bool {
        permission || (terminal.waitingFor?.range(of: "permission", options: .caseInsensitive) != nil)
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
            guard primed, before != now, var kind = Self.kind(before, now, i.terminal) else { continue }
            if kind == .waiting && i.isPermissionPrompt { kind = .security }
            let detail = kind == .waiting || kind == .security ? i.terminal.waitingFor : nil
            out.append(NotifyEvent(session: i.session, project: i.project, title: i.terminal.displayName, kind: kind, detail: detail, external: i.external))
        }
        last = next
        primed = true
        return out
    }

    func status(of session: SessionRef) -> SessionStatus? { last[session] }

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
        if e.kind.bypassesLimit { return .deliver(e, coalesced: 0) }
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

    mutating func release(_ e: NotifyEvent, now: Date) -> Bool {
        let recent = (sent[e.project] ?? []).filter { now.timeIntervalSince($0) < window }
        guard recent.count < perProject else { return false }
        sent[e.project] = recent + [now]
        if let count = held[e.project] { held[e.project] = count > 1 ? count - 1 : nil }
        return true
    }

    func wait(_ project: String, now: Date) -> TimeInterval {
        let recent = (sent[project] ?? []).filter { now.timeIntervalSince($0) < window }
        guard recent.count >= perProject else { return 0 }
        return recent.min().map { window - now.timeIntervalSince($0) } ?? window
    }

    public func heldCount(_ project: String) -> Int { held[project] ?? 0 }
}
