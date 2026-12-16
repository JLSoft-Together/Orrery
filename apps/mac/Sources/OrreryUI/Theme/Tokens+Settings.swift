import SwiftUI

public extension Size {
    static let settingsNavWide: CGFloat = 212
    static let settingsContentMax: CGFloat = 760
    static let paletteMini: CGFloat = 56
    static let paletteMiniBar: CGFloat = 6
    static let paletteMiniLine: CGFloat = 4
    static let paletteMiniStar: CGFloat = 2
    static let pinPip: CGFloat = 10
    static let chordField: CGFloat = 96
    static let dialogList: CGFloat = 420
    static let updateNotes: CGFloat = 260
}

public extension HSVColor {
    var swatch: Color {
        let (r, g, b) = rgb
        return Color(red: r, green: g, blue: b)
    }
}
