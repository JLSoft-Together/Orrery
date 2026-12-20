import Foundation
import Observation
import OrreryUI

@MainActor
@Observable
public final class AppearancePrefs {
    public static let densities = ["compact", "regular", "comfy"]
    public static let densityKey = Density.key
    public static let clearTermKey = ThemeStore.clearTermKey
    public static let starsPanelsKey = ThemeStore.starsPanelsKey
    public static let footerSysKey = "ccm.footerSys"
    public static let viewAllKey = "ccm.next.paletteViewAll"

    @ObservationIgnored private let defaults: UserDefaults
    @ObservationIgnored public var onLook: ((String, Bool, Bool) -> Void)?

    public var density: String {
        didSet {
            guard Self.densities.contains(density) else { density = oldValue; return }
            defaults.set(density, forKey: Self.densityKey)
            notify()
        }
    }
    public var clearTerm: Bool {
        didSet { defaults.set(clearTerm ? "1" : "0", forKey: Self.clearTermKey); notify() }
    }
    public var starsPanels: Bool {
        didSet { defaults.set(starsPanels ? "1" : "0", forKey: Self.starsPanelsKey); notify() }
    }
    public var footerSys: Bool {
        didSet { defaults.set(footerSys, forKey: Self.footerSysKey) }
    }
    public var viewAll: Bool {
        didSet { defaults.set(viewAll ? "1" : "0", forKey: Self.viewAllKey) }
    }

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        let d = defaults.string(forKey: Self.densityKey)
        density = d.flatMap { Self.densities.contains($0) ? $0 : nil } ?? "regular"
        clearTerm = defaults.string(forKey: Self.clearTermKey) == "1"
        starsPanels = defaults.string(forKey: Self.starsPanelsKey) == "1"
        footerSys = defaults.object(forKey: Self.footerSysKey) as? Bool ?? true
        viewAll = defaults.string(forKey: Self.viewAllKey) == "1"
    }
}

extension AppearancePrefs {
    func notify() { onLook?(density, clearTerm, starsPanels) }
}
