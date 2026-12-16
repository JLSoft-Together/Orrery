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
    public static let statusBar: CGFloat = 28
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

    public var font: Font {
        switch self {
        case .body: .system(size: 13)
        case .bodyStrong: .system(size: 13, weight: .medium)
        case .small: .system(size: 12)
        case .smallStrong: .system(size: 12, weight: .medium)
        case .caption: .system(size: 11)
        case .title: .system(size: 15, weight: .semibold)
        case .label: .system(size: 12)
        case .mono: Font(FontRegistry.codeFont(size: 12))
        case .monoSmall: Font(FontRegistry.codeFont(size: 11))
        }
    }

    public var nsFont: NSFont {
        switch self {
        case .body: .systemFont(ofSize: 13)
        case .bodyStrong: .systemFont(ofSize: 13, weight: .medium)
        case .small, .label: .systemFont(ofSize: 12)
        case .smallStrong: .systemFont(ofSize: 12, weight: .medium)
        case .caption: .systemFont(ofSize: 11)
        case .title: .systemFont(ofSize: 15, weight: .semibold)
        case .mono: FontRegistry.codeFont(size: 12)
        case .monoSmall: FontRegistry.codeFont(size: 11)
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
