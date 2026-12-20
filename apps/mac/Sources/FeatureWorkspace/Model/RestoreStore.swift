import Foundation

@MainActor
public final class RestoreStore {
    public static let lastKey = "ccm.mac.restore.last.v1"
    public static let cleanKey = "ccm.mac.restore.clean.v1"
    public static let name = "last"
    public static let writeDelay: Duration = .seconds(1)

    public let previous: SavedLayout?
    public let unclean: Bool
    private let defaults: UserDefaults
    private let delay: Duration
    private var written: SavedLayout?
    private var pending: SavedLayout?
    private var flushTask: Task<Void, Never>?
    private var sawPanes = false

    public init(defaults: UserDefaults = .standard, delay: Duration = RestoreStore.writeDelay) {
        self.defaults = defaults
        self.delay = delay
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        previous = defaults.data(forKey: Self.lastKey).flatMap { try? decoder.decode(SavedLayout.self, from: $0) }.flatMap { $0.paneCount > 0 ? $0 : nil }
        unclean = previous != nil && !defaults.bool(forKey: Self.cleanKey)
        defaults.removeObject(forKey: Self.cleanKey)
        written = previous
    }

    public var run: RestoreRun { RestoreRun(first: true, unclean: unclean) }

    public func note(_ layout: WorkspaceLayout, now: Date = Date()) {
        let snap = layout.snapshot(name: Self.name, now: now)
        guard snap.paneCount > 0 else { return }
        sawPanes = true
        let latest = pending ?? written
        if let latest, latest.groups == snap.groups, latest.tree == snap.tree { return }
        pending = snap
        guard flushTask == nil else { return }
        let wait = delay
        flushTask = Task { [weak self] in
            try? await Task.sleep(for: wait)
            guard !Task.isCancelled else { return }
            self?.flush()
        }
    }

    public func flush() {
        flushTask?.cancel()
        flushTask = nil
        guard let snap = pending else { return }
        pending = nil
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        guard let data = try? encoder.encode(snap) else { return }
        defaults.set(data, forKey: Self.lastKey)
        written = snap
    }

    public func finish(_ layout: WorkspaceLayout) {
        note(layout)
        flush()
        if sawPanes, layout.snapshot(name: Self.name, now: Date()).paneCount == 0 {
            defaults.removeObject(forKey: Self.lastKey)
            written = nil
        }
        defaults.set(true, forKey: Self.cleanKey)
    }
}
