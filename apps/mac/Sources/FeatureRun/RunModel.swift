import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum RunTab: String, CaseIterable, Sendable {
    case log, crash, history
}

@MainActor
@Observable
public final class RunModel {
    public var cwd: String? {
        didSet {
            guard cwd != oldValue else { return }
            resetForCwd()
            loading = Task { await refresh() }
        }
    }

    public private(set) var detect: Load<RunDetectResult?> = .idle
    public internal(set) var configs: Load<[RunConfig]> = .idle
    public internal(set) var devices: Load<[RunDevice]> = .idle
    public private(set) var history: Load<[RunHistoryEntry]> = .idle
    public var configId: String?
    public var deviceId: String?
    public var tab: RunTab = .log {
        didSet { if tab == .history, oldValue != .history { loading = Task { await loadHistory() } } }
    }
    public private(set) var tracker = RunTracker()
    public private(set) var logBuffer = LogBuffer()
    public private(set) var logRows: [LogLine] = []
    public private(set) var crashes: [CrashGroup] = []
    public private(set) var error: String?
    public private(set) var busy = false
    public var sheet: RunSheet? {
        didSet {
            if case .env(let m) = oldValue { m.forget() }
        }
    }
    public internal(set) var problems = RunProblems()
    public let checks: CheckStore
    public var historyDelete: RunHistoryEntry?
    public internal(set) var historyNote: String?
    @ObservationIgnored public var mask: @Sendable (String) -> String = { $0 }
    @ObservationIgnored public var onClearProblems: ((String) -> Void)?
    @ObservationIgnored var scanner: @Sendable ([String], String) -> [TerminalProblem] = { TerminalProblems.scan($0, cwd: $1) }
    @ObservationIgnored var scanDelay = Duration.milliseconds(500)
    @ObservationIgnored var scanTasks: [String: Task<Void, Never>] = [:]
    @ObservationIgnored var scanDirty: Set<String> = []
    public private(set) var logRefs: [LogRef] = []
    @ObservationIgnored public internal(set) var sheetTask: Task<Void, Never>?
    @ObservationIgnored var releaseModel: ReleaseBuildModel?
    @ObservationIgnored public private(set) var loading: Task<Void, Never>?
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored private var listener: UUID?

    public init(hub: ChannelHub) {
        self.hub = hub
        checks = CheckStore(hub: hub)
        checks.mask = { [weak self] in self?.mask($0) ?? $0 }
    }

    public func listen() {
        guard listener == nil else { return }
        listener = hub.listen { [weak self] ev in self?.handle(ev) }
    }

    public func unlisten() {
        if let listener { hub.unlisten(listener) }
        listener = nil
    }

    public var unavailable: ChannelError? {
        for e in [detect.error, configs.error, devices.error] {
            switch e {
            case .offline?, .notPorted?: return e
            default: continue
            }
        }
        return nil
    }

    public var available: Bool { unavailable == nil }
    public var liveId: String? { tracker.liveId }
    public var phase: RunPhase { tracker.phase }
    public var progress: Double? { [.building, .installing].contains(phase) ? tracker.progress : nil }
    public var isFlutterSession: Bool { tracker.current?.type == "flutter" }
    public var canRun: Bool { available && cwd != nil && configId != nil && liveId == nil && !busy }
    public var canStop: Bool { available && liveId != nil }
    public var canReload: Bool { available && liveId != nil && isFlutterSession }
    public var errorMessage: String? { error }

    private func resetForCwd() {
        detect = .idle
        configs = .idle
        devices = .idle
        history = .idle
        historyDelete = nil
        historyNote = nil
        checks.closePicker()
        logRefs = []
        sheet = nil
        configId = nil
        deviceId = nil
        error = nil
    }

    public func refresh() async {
        guard let root = cwd else { return }
        listen()
        detect = .loading
        configs = .loading
        devices = .loading
        async let d = hub.call("ccm:run-detect", RunDTO.rootArgs(root))
        async let c = hub.call("ccm:run-configs", RunDTO.rootArgs(root))
        async let v = hub.call("ccm:run-devices", [])
        let (dr, cr, vr) = await (d, c, v)
        guard cwd == root else { return }
        detect = Load.from(dr) { RunDTO.parseDetect($0) }
        configs = Load.from(cr, RunDTO.parseConfigs)
        devices = Load.from(vr, RunDTO.parseDevices)
        if configId == nil { configId = configs.value?.first?.id }
        if deviceId == nil { deviceId = devices.value?.first?.id }
    }

    public func loadHistory() async {
        guard let root = cwd else { return }
        history = .loading
        history = Load.from(await hub.call("ccm:run-history-list", RunDTO.rootArgs(root)), RunDTO.parseHistory)
    }

    public func run() async {
        guard canRun, let root = cwd, let cfg = configId else { return }
        error = nil
        busy = true
        logBuffer.clear()
        logRefs = []
        refreshLog()
        let r = await hub.call("ccm:run-start", RunDTO.startArgs(root: root, configId: cfg, deviceId: deviceId))
        busy = false
        switch r {
        case .success(let v):
            if case .failure(let issue) = RunDTO.parseResult(v) { error = issue.message }
        case .failure(let e):
            error = e.detail.isEmpty ? e.key : e.detail
        }
    }

    public func stopRun() async {
        guard canStop, let id = liveId else { return }
        _ = await hub.call("ccm:run-stop", RunDTO.stopArgs(sessionId: id))
    }

    public func reload(full: Bool) async {
        guard canReload, let id = liveId else { return }
        _ = await hub.call("ccm:run-reload", RunDTO.reloadArgs(sessionId: id, full: full))
    }

    public func clearLog() {
        logBuffer.clear()
        logRefs = []
        refreshLog()
    }

    public func crashLines(_ g: CrashGroup) -> [String] {
        logBuffer.lines.dropFirst(g.lastIndex).prefix(30).map(\.text)
    }

    public func crashPrompt(_ g: CrashGroup) -> String {
        Crash.prompt(g, lines: crashLines(g))
    }

    public func push(_ lines: [RunLogLine]) {
        logBuffer.append(lines)
        if let s = tracker.current, !["flutter", "android"].contains(s.type), !s.cwd.isEmpty, s.cwd == cwd {
            LogRef.add(lines.map(\.text), root: s.cwd, into: &logRefs)
        }
        refreshLog()
    }

    private func refreshLog() {
        let base = logBuffer.dropped
        logRows = logBuffer.lines.enumerated().map { LogLine(id: base + $0.offset, text: $0.element.text, tone: $0.element.isError ? .status(.error) : .secondary) }
        crashes = Crash.group(Crash.blocks(logBuffer.lines))
    }

    func handle(_ ev: ChannelEvent) {
        guard ev.name == "ccm:run-event", let e = RunDTO.parseEvent(ev.payload) else { return }
        switch e {
        case .log(let sid, let lines):
            if tracker.current == nil || tracker.current?.id == sid { push(lines) }
        case .error(_, let err) where err.file.isEmpty:
            error = mask(err.message)
        case .error:
            break
        case .devices(let d):
            devices = .ready(d)
        case .configs(let root, let cs):
            if root == cwd { configs = .ready(cs) }
        case .session, .projects:
            break
        }
        tracker.apply(e)
        if let scan = problems.apply(Self.masked(e, mask)) { scheduleScan(scan) }
        releaseModel?.apply(e)
    }
}

extension RunModel {
    static func masked(_ e: RunEvent, _ mask: (String) -> String) -> RunEvent {
        guard case .error(let sid, var err) = e else { return e }
        err.message = mask(err.message)
        return .error(sessionId: sid, error: err)
    }

    public func clearProblems() {
        guard let root = cwd else { return }
        clearProblems(under: root)
    }

    public func clearProblems(under root: String) {
        onClearProblems?(root)
        problems.clear(under: root)
        checks.clear(under: root)
    }
}
