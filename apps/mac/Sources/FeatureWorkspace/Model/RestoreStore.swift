import Foundation

@MainActor
public final class RestoreStore {
    public static let lastKey = "ccm.mac.restore.last.v1"
    public static let cleanKey = "ccm.mac.restore.clean.v1"
    public static let name = "last"

    public let previous: SavedLayout?
    public let unclean: Bool
    private let defaults: UserDefaults
    private var written: SavedLayout?

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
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
        if let written, written.groups == snap.groups, written.tree == snap.tree { return }
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        guard let data = try? encoder.encode(snap) else { return }
        defaults.set(data, forKey: Self.lastKey)
        written = snap
    }

    public func finish(_ layout: WorkspaceLayout) {
        note(layout)
        defaults.set(true, forKey: Self.cleanKey)
    }
}
