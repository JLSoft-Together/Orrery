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
            case .gap:
                let source = self.source
                Task.detached { await source.send(MonitorWire.resyncMessage()) }
            case .stale:
                break
            }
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
