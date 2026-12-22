import Foundation
@preconcurrency import OrreryFFI

public enum HubOpen: Sendable, Equatable {
    case attach(id: String, view: Bool)
    case shell(cwd: String?)
    case agent(preset: String, cwd: String?, model: String?)
    case agentResume(preset: String, cwd: String?, model: String?, resume: String)
    case ticket(preset: String, cwd: String?, resume: String?, ticket: String)

    public var spawned: Bool {
        if case .attach = self { return false }
        return true
    }

    var dto: TermOpenDto {
        switch self {
        case .attach(let id, let view): .attach(id: id, view: view)
        case .shell(let cwd): .shell(cwd: cwd)
        case .agent(let preset, let cwd, let model): .agent(preset: preset, cwd: cwd, model: model)
        case .agentResume(let preset, let cwd, let model, let resume): .agentResume(preset: preset, cwd: cwd, model: model, resume: resume)
        case .ticket(let preset, let cwd, let resume, let ticket): .ticket(preset: preset, cwd: cwd, resume: resume, ticket: ticket)
        }
    }
}

public enum HubEvent: Sendable, Equatable {
    case ready(id: String, pid: Int, cwd: String, replay: Bool)
    case data([UInt8])
    case resized(cols: Int, rows: Int)
    case marks(HubMarks)
    case exit(Int)
    case gone
    case error(String)
    case closed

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
        case .resized(let cols, let rows): self = .resized(cols: Int(cols), rows: Int(rows))
        case .marks(let marks): self = .marks(HubMarks(marks))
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
    func bookmarks() -> [HubBookmark]
    func toggleBookmark(line: Int) -> HubBookmarkToggle?
    func setReadPaused(_ paused: Bool)
}

public extension HubPane {
    func setReadPaused(_ paused: Bool) {}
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
    func openHot(_ what: HubOpen, cols: Int, rows: Int, paneId: UInt64) async -> HubSession?
    func ownerOf(_ pid: Int) async -> String?
    func sendKeys(owner: String, bytes: [UInt8]) async -> Bool
    func menuChoices(owner: String) async -> HubMenu?
    func answerMenu(owner: String, item: Int) async -> Bool
}

public extension TerminalHub {
    func openHot(_ what: HubOpen, cols: Int, rows: Int, paneId: UInt64) async -> HubSession? {
        await open(what, cols: cols, rows: rows)
    }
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
        let mark = preset == "codex" ? "resume" : "--resume"
        if let i = parts.firstIndex(of: mark), i + 1 < parts.count { return .agentResume(preset: preset, cwd: cwd, model: model, resume: parts[i + 1]) }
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
    func setReadPaused(_ paused: Bool) { pane.setReadPaused(paused: paused) }

    func bookmarks() -> [HubBookmark] {
        pane.bookmarks().map { HubBookmark(id: $0.id, kind: $0.kind, line: Int($0.line), detail: $0.detail) }
    }

    func toggleBookmark(line: Int) -> HubBookmarkToggle? {
        let r = pane.toggleBookmark(line: Int64(line))
        return HubBookmarkToggle(added: r.added, removed: r.removed)
    }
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
        await open(what, cols: cols, rows: rows, paneId: nil)
    }

    public func openHot(_ what: HubOpen, cols: Int, rows: Int, paneId: UInt64) async -> HubSession? {
        await open(what, cols: cols, rows: rows, paneId: paneId)
    }

    private func open(_ what: HubOpen, cols: Int, rows: Int, paneId: UInt64?) async -> HubSession? {
        guard let host = await slot.wait() else { return nil }
        let (events, cont) = AsyncStream.makeStream(of: HubEvent.self, bufferingPolicy: .unbounded)
        let sink = HubSink(cont: cont)
        let dto = what.dto
        let opened = await Task.detached(priority: .userInitiated) { () -> TermPaneFfi? in
            let hub = host.handle.termHub()
            let c = UInt16(clamping: cols), r = UInt16(clamping: rows)
            guard let paneId else { return try? hub.open(what: dto, cols: c, rows: r, sink: sink) }
            return try? hub.openHot(what: dto, cols: c, rows: r, paneId: paneId, sink: sink)
        }.value
        guard let opened else {
            cont.finish()
            return nil
        }
        return HubSession(pane: FfiHubPane(pane: opened), events: events)
    }

    public func ownerOf(_ pid: Int) async -> String? {
        guard let host = await slot.current(), let pid = UInt32(exactly: pid) else { return nil }
        return await Task.detached(priority: .userInitiated) { host.handle.termHub().ownerOf(pid: pid) }.value
    }

    public func sendKeys(owner: String, bytes: [UInt8]) async -> Bool {
        guard let host = await slot.current(), !bytes.isEmpty else { return false }
        let data = Data(bytes)
        return await Task.detached(priority: .userInitiated) {
            (try? host.handle.termHub().sendKeys(owner: owner, bytes: data)) != nil
        }.value
    }

    public func menuChoices(owner: String) async -> HubMenu? {
        guard let host = await slot.current() else { return nil }
        return await Task.detached(priority: .userInitiated) {
            host.handle.termHub().menuChoices(owner: owner).map(HubMenu.init)
        }.value
    }

    public func answerMenu(owner: String, item: Int) async -> Bool {
        guard let host = await slot.current(), let item = UInt32(exactly: item) else { return false }
        return await Task.detached(priority: .userInitiated) {
            (try? host.handle.termHub().answerMenu(owner: owner, item: item)) != nil
        }.value
    }
}
