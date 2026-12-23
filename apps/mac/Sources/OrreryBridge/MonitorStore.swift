import Foundation
import Observation

@MainActor
@Observable
public final class MonitorStore {
    public private(set) var state: MonitorState
    public private(set) var connection: ConnectionState = .connecting
    public private(set) var fromCache: Bool
    public private(set) var sourceLabel: String

    @ObservationIgnored private let source: any SessionSource
    @ObservationIgnored private let cache: SnapshotCache?
    @ObservationIgnored private var pump: Task<Void, Never>?
    @ObservationIgnored private var saveTask: Task<Void, Never>?

    public init(source: any SessionSource, cache: SnapshotCache? = nil, seed: MonitorSnapshot? = nil) {
        self.source = source
        self.cache = cache
        self.sourceLabel = source.label
        if let seed {
            state = MonitorState(snapshot: seed)
            fromCache = true
        } else {
            state = MonitorState()
            fromCache = false
        }
    }

    public var derived: (any DerivedFeed)? { source.derived }

    public var isStale: Bool {
        switch connection {
        case .live, .fixture: false
        default: true
        }
    }

    public func start() {
        guard pump == nil else { return }
        let stream = source.updates()
        pump = Task { [weak self] in
            for await update in stream {
                guard let self else { return }
                await self.handle(update)
            }
        }
    }

    public func stop() {
        pump?.cancel()
        pump = nil
    }

    private func handle(_ update: SourceUpdate) async {
        switch update {
        case .state(let s):
            connection = s
        case .message(let m):
            var next = state
            switch next.apply(m) {
            case .applied:
                state = next
                fromCache = false
                scheduleSave()
                if connection == .live, m.events.contains(where: { if case .snapshot = $0 { true } else { false } }) {
                    send(.toolSpans(terminalId: nil))
                }
            case .gap:
                let source = self.source
                Task.detached { await source.send(MonitorWire.resyncMessage()) }
            case .stale:
                break
            }
        case .entities(let e):
            var next = state
            next.apply(e)
            state = next
            fromCache = false
            scheduleSave()
            if e.full, connection == .live { send(.toolSpans(terminalId: nil)) }
        }
    }

    public func send(_ command: ClientCommand) {
        if let local = Self.optimistic(command, state: state) {
            var next = state
            next.apply(local)
            state = next
        }
        let source = self.source
        let text = command.json
        Task.detached { await source.send(text) }
    }

    static func optimistic(_ command: ClientCommand, state: MonitorState) -> MonitorEvent? {
        switch command {
        case .alias(let id, let alias):
            guard state.terminals[id] != nil else { return nil }
            return .terminalUpdated(.object(["id": .string(id), "alias": alias.map { .string($0) } ?? .null]))
        case .dismiss(let id):
            guard let t = state.terminals[id], t.isEnded else { return nil }
            return .terminalRemoved(id)
        case .note(let id, let note):
            guard state.terminals[id] != nil else { return nil }
            return .terminalUpdated(.object(["id": .string(id), "note": note.map { .string($0) } ?? .null]))
        case .snooze(let id, let minutes):
            guard let t = state.terminals[id] else { return nil }
            var map = state.snoozes
            if let minutes {
                guard SnoozeRules.allowed(t), let e = SnoozeRules.entry(minutes: minutes, now: Date(), since: t.statusSince) else { return nil }
                map[id] = e
            } else {
                guard map[id] != nil else { return nil }
                map[id] = nil
            }
            return .snoozes(map)
        case .toolSpans, .favoriteToggle, .history, .heatmap, .timeline, .toolStats, .sensitiveIgnore, .promptSearchStart, .promptSearchCancel, .notifyUpdate, .notifyTest, .presence:
            return nil
        }
    }

    private func scheduleSave() {
        guard let cache, connection != .fixture else { return }
        saveTask?.cancel()
        let snap = state.snapshot
        saveTask = Task.detached(priority: .utility) {
            try? await Task.sleep(for: .seconds(2))
            if Task.isCancelled { return }
            cache.save(snap)
        }
    }
}

extension MonitorState {
    public var snapshot: MonitorSnapshot {
        var s = MonitorSnapshot(terminals: orderedTerminals, agents: Array(agents.values), activity: Array(activity.suffix(100)), limits: limits)
        s.codexLimits = codexLimits
        s.usage = usage
        s.favorites = favorites
        s.snoozes = snoozes.isEmpty ? nil : snoozes
        return s
    }
}

public struct SnapshotCache: Sendable {
    public let url: URL

    public init(url: URL) {
        self.url = url
    }

    public static func standard(bundleId: String) -> SnapshotCache {
        let base = FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask).first ?? URL(fileURLWithPath: NSTemporaryDirectory())
        return SnapshotCache(url: base.appendingPathComponent(bundleId).appendingPathComponent("monitor-snapshot-v1.json"))
    }

    public func load() -> MonitorSnapshot? {
        guard let data = try? Data(contentsOf: url) else { return nil }
        return try? JSONDecoder().decode(MonitorSnapshot.self, from: data)
    }

    public func save(_ snapshot: MonitorSnapshot) {
        guard let data = try? JSONEncoder().encode(snapshot) else { return }
        try? FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try? data.write(to: url, options: .atomic)
    }
}
