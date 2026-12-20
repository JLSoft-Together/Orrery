import SwiftUI
import AppKit
import OrreryBridge

public enum Space {
    public static let xxs: CGFloat = 2
    public static let xs: CGFloat = 4
    public static let sm: CGFloat = 6
    public static let md: CGFloat = 8
    public static let lg: CGFloat = 10
    public static let xl: CGFloat = 12
    public static let xxl: CGFloat = 14
    public static let x3: CGFloat = 18
    public static let x4: CGFloat = 24
    public static let x5: CGFloat = 32
    public static let pad: CGFloat = 16
    public static let padLg: CGFloat = 20
    public static let treeIndent: CGFloat = 10
}

public enum Radius {
    public static let tag: CGFloat = 6
    public static let control: CGFloat = 8
    public static let card: CGFloat = 12
    public static let dialog: CGFloat = 18
}

public enum Size {
    public static let rail: CGFloat = 264
    public static let row: CGFloat = 32
    public static let tab: CGFloat = 28
    public static let tabStrip: CGFloat = 36
    public static let paneHead: CGFloat = 34
    public static let statusBar: CGFloat = Dim.StatusBar.height
    public static let titleBar: CGFloat = 36
    public static let button: CGFloat = 28
    public static let control: CGFloat = 22
    public static let chip: CGFloat = 24
    public static let tag: CGFloat = 16
    public static let kbd: CGFloat = 18
    public static let field: CGFloat = 44
    public static let seam: CGFloat = 1
    public static let seamHit: CGFloat = 8
    public static let foldSlot: CGFloat = IconSize.xs.rawValue + 4
    public static let dot: CGFloat = 8
    public static let avatar: CGFloat = 22
    public static let tabMax: CGFloat = 210
    public static let meter: CGFloat = 48
    public static let meterHeight: CGFloat = 6
    public static let palette: CGFloat = 560
    public static let paletteList: CGFloat = 360
    public static let readable: CGFloat = 560
    public static let promptMin: CGFloat = 36
    public static let pageHead: CGFloat = 48
    public static let dialog: CGFloat = 640
    public static let option: CGFloat = 40
    public static let optionCompact: CGFloat = 36
    public static let radio: CGFloat = 14
    public static let trafficLights: CGFloat = 78
    public static let filesTree: CGFloat = 260
    public static let changesList: CGFloat = 280
    public static let gutter: CGFloat = 44
    public static let codeRow: CGFloat = 18
    public static let findField: CGFloat = 220
    public static let settings = CGSize(width: 720, height: 500)
    public static let settingsNav: CGFloat = 168
    public static let settingsLabel: CGFloat = 200
    public static let textArea: CGFloat = 44
    public static let commentField: CGFloat = 320
    public static let splitComments: CGFloat = 160
    public static let toolbarHint: CGFloat = 26
    public static let focusRing: CGFloat = 2
    public static let timelineRow: CGFloat = 18
    public static let timelineBar: CGFloat = 6
    public static let timelineMin: CGFloat = 2
    public static let timelineLabel: CGFloat = 168
    public static let orbitCard: CGFloat = 280
    public static let detailPanel: CGFloat = 440
    public static let statColumn: CGFloat = 76
    public static let quotaMeter: CGFloat = 160
    public static let boardStrip: CGFloat = 40
    public static let boardColumn: CGFloat = 260
    public static let commandBar: CGFloat = 32
    public static let commandPanel: CGFloat = 220
    public static let commandColumn: CGFloat = 180
    public static let compactWidth: CGFloat = 720
    public static let peek: CGFloat = 288
    public static let noteField: CGFloat = 120
    public static let overview: CGFloat = 900
    public static let overviewCard: CGFloat = 260
    public static let toast: CGFloat = 360
    public static let pageNav: CGFloat = 200
    public static let logRow: CGFloat = 18
    public static let sizeBar: CGFloat = 120
    public static let heatCell: CGFloat = 14
    public static let qrModule: CGFloat = 5
    public static let treemap: CGFloat = 320
    public static let queueList: CGFloat = 280
    public static let planDialog = CGSize(width: 720, height: 560)
    public static let pickerDialog = CGSize(width: 560, height: 440)
    public static let settingsSearch: CGFloat = 200
    public static let settingsLarge = CGSize(width: 1040, height: 760)
    public static let treeRow: CGFloat = 24
    public static let selectList: CGFloat = 280
    public static let sideSheet: CGFloat = 420
    public static let colorPad: CGFloat = 140
    public static let colorPickerWidth: CGFloat = 240
    public static let fontField: CGFloat = 200
}

public enum IconSize: CGFloat, Sendable {
    case xs = 9
    case sm = 11
    case md = 12
    case lg = 14
    case xl = 22
}

public enum Elevation: Sendable {
    case flat, hairline, raised, floating
}

public enum Surface: Sendable {
    case canvas, chrome, surface, raised, sunken, well, seam, selected, hover, clear

    public func rgba(_ p: Palette) -> RGBA {
        switch self {
        case .canvas: p.canvas
        case .chrome: p.chrome
        case .surface: p.surface
        case .raised: p.raised
        case .sunken: p.sunken
        case .well: p.well
        case .seam: p.line
        case .selected: p.selected
        case .hover: p.hover
        case .clear: RGBA(0, alpha: 0)
        }
    }
}

public enum TypeStyle: Sendable {
    case body, bodyStrong, small, smallStrong, caption, title, label, mono, monoSmall
    case tiny, tinyStrong, captionStrong, bodyLarge, bodyLargeStrong, heading, pageTitle

    var spec: (size: CGFloat, weight: Font.Weight, mono: Bool) {
        switch self {
        case .body: (13, .regular, false)
        case .bodyStrong: (13, .medium, false)
        case .small, .label: (12, .regular, false)
        case .smallStrong: (12, .medium, false)
        case .caption: (11, .regular, false)
        case .title: (15, .semibold, false)
        case .mono: (12, .regular, true)
        case .monoSmall: (11, .regular, true)
        case .tiny: (10, .regular, false)
        case .tinyStrong: (10, .medium, false)
        case .captionStrong: (11, .semibold, false)
        case .bodyLarge: (14, .regular, false)
        case .bodyLargeStrong: (14, .medium, false)
        case .heading: (18, .semibold, false)
        case .pageTitle: (24, .semibold, false)
        }
    }

    public var font: Font {
        let (size, weight, mono) = spec
        if mono { return Font(Fonts.code(size: size, scaled: false)) }
        let sel = Fonts.selection
        if sel.ui == FontSelection.systemId { return .system(size: size * CGFloat(sel.scale), weight: weight) }
        return Font(nsFont)
    }

    public var nsFont: NSFont {
        let (size, weight, mono) = spec
        if mono { return Fonts.code(size: size, scaled: false) }
        return Fonts.ui(size: size, weight: Self.nsWeight(weight))
    }

    static func nsWeight(_ w: Font.Weight) -> NSFont.Weight {
        switch w {
        case .medium: .medium
        case .semibold: .semibold
        default: .regular
        }
    }
}

public enum Tone: Sendable, Equatable {
    case primary, secondary, tertiary, accent, inverse, status(SessionStatus), agentClaude, agentCodex

    public func rgba(_ p: Palette) -> RGBA {
        switch self {
        case .primary: p.ink
        case .secondary: p.ink2
        case .tertiary: p.ink3
        case .accent: p.accent
        case .inverse: p.canvas
        case .status(let s): s.tint(p)
        case .agentClaude: p.agentClaude
        case .agentCodex: p.agentCodex
        }
    }
}

extension View {
    public func kitSurface(_ surface: Surface) -> some View {
        modifier(SurfaceModifier(surface: surface))
    }
}

struct SurfaceModifier: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    let surface: Surface

    func body(content: Content) -> some View {
        content.background(surface.rgba(theme.palette).color)
    }
}
