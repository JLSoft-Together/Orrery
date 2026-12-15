import Foundation
import Observation

@MainActor
@Observable
public final class LayoutStore {
    public static let key = "ccm.mac.layouts.v1"
    public static let maxEntries = 20

    public private(set) var layouts: [SavedLayout] = []
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        if let data = defaults.data(forKey: Self.key) {
            let decoder = JSONDecoder()
            decoder.dateDecodingStrategy = .iso8601
            layouts = ((try? decoder.decode([SavedLayout].self, from: data)) ?? []).sorted { $0.savedAt > $1.savedAt }
        }
    }

    public func save(_ layout: SavedLayout) {
        var item = layout
        item.name = layout.name.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !item.name.isEmpty else { return }
        layouts.removeAll { $0.name == item.name }
        layouts.append(item)
        commit()
    }

    public func delete(_ name: String) {
        layouts.removeAll { $0.name == name }
        commit()
    }

    @discardableResult
    public func rename(from old: String, to new: String) -> Bool {
        let name = new.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !name.isEmpty, let i = layouts.firstIndex(where: { $0.name == old }) else { return false }
        if name == old { return true }
        guard !layouts.contains(where: { $0.name == name }) else { return false }
        layouts[i].name = name
        commit()
        return true
    }

    private func commit() {
        layouts.sort { $0.savedAt > $1.savedAt }
        if layouts.count > Self.maxEntries { layouts.removeLast(layouts.count - Self.maxEntries) }
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        if let data = try? encoder.encode(layouts) { defaults.set(data, forKey: Self.key) }
    }
}
