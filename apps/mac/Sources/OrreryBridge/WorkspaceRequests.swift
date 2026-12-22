import Foundation
@preconcurrency import OrreryFFI

public enum PaneRequestKind: Sendable, Equatable {
    case term, file, changes, log, run, browser

    init(_ dto: PaneKindDto) {
        self = switch dto {
        case .term: .term
        case .file: .file
        case .changes: .changes
        case .log: .log
        case .run: .run
        case .browser: .browser
        }
    }
}

public struct PaneOpenRequest: Sendable, Equatable {
    public var key: String
    public var kind: PaneRequestKind
    public var preset: String
    public var cwd: String?
    public var resume: String?
    public var ticket: String?
    public var path: String?
    public var line: Int?
    public var group: String?
    public var reveal: Bool

    public init(key: String, kind: PaneRequestKind = .term, preset: String = "shell", cwd: String? = nil, resume: String? = nil, ticket: String? = nil, path: String? = nil, line: Int? = nil, group: String? = nil, reveal: Bool = false) {
        self.key = key
        self.kind = kind
        self.preset = preset
        self.cwd = cwd
        self.resume = resume
        self.ticket = ticket
        self.path = path
        self.line = line
        self.group = group
        self.reveal = reveal
    }
}

public enum PaneRequest: Sendable, Equatable {
    case open(PaneOpenRequest)
    case close(key: String, confirm: Bool)
    case rename(key: String, name: String)
    case move(key: String, group: String)
    case show(key: String, path: String?, line: Int?, focus: Bool)
    case wake(key: String)

    init(_ dto: PaneRequestDto) {
        self = switch dto {
        case .open(let o):
            .open(PaneOpenRequest(
                key: o.key, kind: PaneRequestKind(o.kind), preset: o.preset, cwd: o.cwd, resume: o.resume, ticket: o.ticket,
                path: o.path, line: o.line.map(Int.init), group: o.tab, reveal: o.reveal
            ))
        case .close(let key, let confirm): .close(key: key, confirm: confirm)
        case .rename(let key, let name): .rename(key: key, name: name)
        case .move(let key, let tab): .move(key: key, group: tab)
        case .show(let key, let path, let line, let focus): .show(key: key, path: path, line: line.map(Int.init), focus: focus)
        case .wake(let key): .wake(key: key)
        }
    }
}

public struct PaneRequestBatch: Sendable, Equatable {
    public var seq: UInt64
    public var items: [PaneRequest]

    public init(seq: UInt64, items: [PaneRequest]) {
        self.seq = seq
        self.items = items
    }
}

public struct FfiPaneRequests: Sendable {
    let handle: CoreHandle

    public init(handle: CoreHandle) {
        self.handle = handle
    }

    public func take() -> PaneRequestBatch {
        let batch = wsTakeRequests(core: handle)
        return PaneRequestBatch(seq: batch.seq, items: batch.items.map(PaneRequest.init))
    }
}

public extension HubOpen {
    var isShell: Bool {
        switch self {
        case .shell: true
        case .ticket(let preset, _, _, _): preset == "shell"
        default: false
        }
    }

    static func requested(_ r: PaneOpenRequest) -> HubOpen {
        let resume = r.resume.flatMap { $0.isEmpty ? nil : $0 }
        if let ticket = r.ticket, !ticket.isEmpty { return .ticket(preset: r.preset, cwd: r.cwd, resume: resume, ticket: ticket) }
        if r.preset == "shell" { return .shell(cwd: r.cwd) }
        if let resume { return .agentResume(preset: r.preset, cwd: r.cwd, model: nil, resume: resume) }
        return .agent(preset: r.preset, cwd: r.cwd, model: nil)
    }
}
