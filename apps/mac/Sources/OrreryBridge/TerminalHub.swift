import Foundation
@preconcurrency import OrreryFFI

public enum HubOpen: Sendable, Equatable {
    case attach(id: String, view: Bool)
    case shell(cwd: String?)
    case agent(preset: String, cwd: String?, model: String?)

    public var spawned: Bool {
        if case .attach = self { return false }
        return true
    }

    var dto: TermOpenDto {
        switch self {
        case .attach(let id, let view): .attach(id: id, view: view)
        case .shell(let cwd): .shell(cwd: cwd)
        case .agent(let preset, let cwd, let model): .agent(preset: preset, cwd: cwd, model: model)
        }
    }
}

public enum HubEvent: Sendable, Equatable {
    case ready(id: String, pid: Int, cwd: String, replay: Bool)
    case data([UInt8])
    case exit(Int)
    case gone
    case error(String)
    case closed
    case noop

    public var ends: Bool {
        switch self {
        case .gone, .closed: true
        default: false
        }
    }

    init(_ dto: TermEventDto) {
        switch dto {
        case .ready(let id, let pid, let cwd, let replay, _, _): self = .ready(id: id, pid: Int(pid), cwd: cwd, replay: replay)
        case .data(let bytes): self = .data([UInt8](bytes))
        case .resized, .marks: self = .noop
        case .exit(let code): self = .exit(Int(code))
        case .gone: self = .gone
        case .error(let message): self = .error(message)
        case .closed: self = .closed
        }
    }
}

public protocol HubPane: Sendable {
    @discardableResult func input(_ bytes: [UInt8]) -> Bool
    func resize(cols: Int, rows: Int)
    func detach()
    func kill()
}

public struct HubSession: Sendable {
    public let pane: any HubPane
    public let events: AsyncStream<HubEvent>

    public init(pane: any HubPane, events: AsyncStream<HubEvent>) {
        self.pane = pane
        self.events = events
    }
}

public protocol TerminalHub: Sendable {
    func open(_ what: HubOpen, cols: Int, rows: Int) async -> HubSession?
    func owners(_ pids: [Int]) async -> [Int: String]
}

public enum HubPlan {
    public static func open(owner: String?, hasSession: Bool, cwd: String?, command: String?) -> HubOpen? {
        if let owner, !owner.isEmpty { return .attach(id: owner, view: false) }
        if hasSession { return .shell(cwd: cwd) }
        guard let command else { return .shell(cwd: cwd) }
        guard AgentCommand.isAgent(command), AgentCommand.isSafe(command) else { return nil }
        let parts = command.split(separator: " ").map(String.init)
        let preset = parts[0]
        var model: String?
        if let i = parts.firstIndex(where: { $0 == "--model" || $0 == "-m" }), i + 1 < parts.count { model = parts[i + 1] }
        return .agent(preset: preset, cwd: cwd, model: model)
    }
}

public enum PasteText {
    public static func clean(_ text: String) -> String {
        var clean = text.replacingOccurrences(of: "\u{1b}", with: "").replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
        while clean.last == "\n" || clean.last == " " { clean.removeLast() }
        return clean
    }

    public static func bracketed(_ text: String) -> [UInt8] {
        Array(("\u{1b}[200~" + clean(text) + "\u{1b}[201~").utf8)
    }
}

final class FfiHubPane: HubPane {
    let pane: TermPaneFfi

    init(pane: TermPaneFfi) {
        self.pane = pane
    }

    func input(_ bytes: [UInt8]) -> Bool { pane.input(bytes: Data(bytes)) }
    func resize(cols: Int, rows: Int) { pane.resize(cols: UInt16(clamping: cols), rows: UInt16(clamping: rows)) }
    func detach() { pane.detach() }
    func kill() { pane.kill() }
}

final class HubSink: TermSinkCallback {
    let cont: AsyncStream<HubEvent>.Continuation

    init(cont: AsyncStream<HubEvent>.Continuation) {
        self.cont = cont
    }

    func onEvent(event: TermEventDto) {
        let ev = HubEvent(event)
        cont.yield(ev)
        if ev.ends { cont.finish() }
    }
}

public final class FfiTerminalHub: TerminalHub {
    private let slot: CoreSlot

    public init(slot: CoreSlot) {
        self.slot = slot
    }

    public func open(_ what: HubOpen, cols: Int, rows: Int) async -> HubSession? {
        guard let host = await slot.wait() else { return nil }
        let (events, cont) = AsyncStream.makeStream(of: HubEvent.self, bufferingPolicy: .unbounded)
        let sink = HubSink(cont: cont)
        let dto = what.dto
        let opened = await Task.detached(priority: .userInitiated) { () -> TermPaneFfi? in
            try? host.handle.termHub().open(what: dto, cols: UInt16(clamping: cols), rows: UInt16(clamping: rows), sink: sink)
        }.value
        guard let opened else {
            cont.finish()
            return nil
        }
        return HubSession(pane: FfiHubPane(pane: opened), events: events)
    }

    public func owners(_ pids: [Int]) async -> [Int: String] {
        guard let host = await slot.current() else { return [:] }
        let asked = pids.compactMap { UInt32(exactly: $0) }
        guard !asked.isEmpty else { return [:] }
        let found = await Task.detached(priority: .userInitiated) { host.handle.termHub().owners(pids: asked) }.value
        return Dictionary(uniqueKeysWithValues: found.map { (Int($0.key), $0.value) })
    }
}
