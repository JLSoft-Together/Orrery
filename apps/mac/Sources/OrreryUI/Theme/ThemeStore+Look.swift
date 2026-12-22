import Foundation

extension ThemeStore {
    public nonisolated static let clearTermKey = "ccm.next.clearTerm"
    public nonisolated static let starsPanelsKey = "ccm.starsPanels"

    public var panelsClear: Bool { starsPanels && starsOn }

    public var terminalClear: Bool { clearTerm || panelsClear }

    public var terminalPalette: Palette {
        guard terminalClear else { return palette }
        var p = palette
        p.terminal.background = p.terminal.background.with(alpha: 0)
        return p
    }

    public func surfaceColor(_ surface: Surface) -> RGBA {
        switch surface {
        case .surface where panelsClear: RGBA(0, alpha: 0)
        case .well where panelsClear: RGBA(0, alpha: 0)
        case .well where clearTerm: palette.canvas
        default: surface.rgba(palette)
        }
    }

    public func applyLook(density: String, clearTerm: Bool, starsPanels: Bool) {
        let d = Density(stored: density)
        if self.density != d { self.density = d }
        if self.clearTerm != clearTerm { self.clearTerm = clearTerm }
        if self.starsPanels != starsPanels { self.starsPanels = starsPanels }
    }

    static func loadLook(_ defaults: UserDefaults) -> (Density, Bool, Bool) {
        (
            Density(stored: defaults.string(forKey: Density.key)),
            defaults.string(forKey: clearTermKey) == "1",
            defaults.string(forKey: starsPanelsKey) == "1"
        )
    }
}
