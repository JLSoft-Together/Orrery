import SwiftUI
import Observation

@MainActor
@Observable
public final class ThemeStore {
    public static let prefKey = "ccm.mac.theme"

    public var id: ThemeId {
        didSet {
            palette = id.palette
            defaults.set(id.rawValue, forKey: Self.prefKey)
        }
    }
    public private(set) var palette: Palette
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard, override: String? = nil) {
        self.defaults = defaults
        let saved = override ?? defaults.string(forKey: Self.prefKey)
        let initial = saved.flatMap(ThemeId.init(rawValue:)) ?? .orreryDark
        id = initial
        palette = initial.palette
    }

    public func cycle() {
        let all = ThemeId.allCases
        let i = all.firstIndex(of: id) ?? 0
        id = all[(i + 1) % all.count]
    }
}

