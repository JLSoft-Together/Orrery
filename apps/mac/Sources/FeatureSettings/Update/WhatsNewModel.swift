import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class WhatsNewModel {
    public let releases: [ReleaseDto]
    public let version: String
    public var expanded: Set<String> = []
    @ObservationIgnored private let defaults: UserDefaults

    public init(version: String, defaults: UserDefaults = .standard, releases: [ReleaseDto] = ChangelogBridge.releases()) {
        self.version = version
        self.defaults = defaults
        self.releases = releases
        expanded = Self.initial(releases, version)
    }

    static func initial(_ releases: [ReleaseDto], _ version: String) -> Set<String> {
        let cur = releases.contains { $0.version == version } ? version : releases.first?.version
        return cur.map { [$0] } ?? []
    }

    public var seen: String? { defaults.string(forKey: ChangelogBridge.seenKey) }
    public var allOpen: Bool { !releases.isEmpty && expanded.count == releases.count }
    public var due: Bool { ChangelogBridge.shouldShow(seen: seen, current: version) }

    public func markSeen() {
        guard !version.isEmpty, version != "dev" else { return }
        defaults.set(version, forKey: ChangelogBridge.seenKey)
    }

    public func offer(fresh: Bool) -> Bool {
        if seen == nil, fresh { markSeen() }
        return due && version != "dev"
    }

    public func present() {
        expanded = Self.initial(releases, version)
    }

    public func toggle(_ v: String) {
        if expanded.contains(v) { expanded.remove(v) } else { expanded.insert(v) }
    }

    public func toggleAll() {
        expanded = allOpen ? [] : Set(releases.map(\.version))
    }

    public func isCurrent(_ r: ReleaseDto) -> Bool { r.version == version }

    public static func isFresh(_ defaults: UserDefaults = .standard) -> Bool {
        let keys = ["ccm.setupDone", "ccm.tourDone", "ccm.tourWorkspaceDone"].filter { defaults.object(forKey: $0) != nil }
        return ChangelogBridge.isFresh(presentKeys: keys)
    }

    public func text(_ item: ChangeItemDto) -> String { L.language == .vi || (L.language == .system && L.locale.identifier.hasPrefix("vi")) ? item.vi : item.en }
}
