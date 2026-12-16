import SwiftUI
import OrreryBridge

public struct ShadowSpec: Sendable, Equatable {
    public var dy: CGFloat
    public var blur: CGFloat
    public var spread: CGFloat
    public var color: RGBA

    public var radius: CGFloat { blur / 2 }
}

public struct ElevationChrome: Sendable, Equatable {
    public static let hairlineWidth: CGFloat = 1
    static let raisedDy: CGFloat = 1
    static let raisedBlur: CGFloat = 2
    static let raisedSpread: CGFloat = 0
    static let floatingDy: CGFloat = 12
    static let floatingBlur: CGFloat = 32
    static let floatingSpread: CGFloat = -8

    public var hairline: RGBA
    public var shadowRaised: RGBA
    public var shadowFloating: RGBA
    public var tintHover: RGBA
    public var tintSelected: RGBA
    public var tintAccent: RGBA

    public init(_ dto: ChromeDto) {
        hairline = RGBA(rgba8: dto.hairline)
        shadowRaised = RGBA(rgba8: dto.shadowRaised)
        shadowFloating = RGBA(rgba8: dto.shadowFloating)
        tintHover = RGBA(rgba8: dto.tintHover)
        tintSelected = RGBA(rgba8: dto.tintSelected)
        tintAccent = RGBA(rgba8: dto.tintAccent)
    }

    public static let frame = ElevationChrome(ThemeBridge.chrome(key: "orrery-dark", custom: nil, random: nil)!)

    public static func resolve(_ id: ThemeId, custom: String?, random: String?) -> ElevationChrome {
        guard let dto = ThemeBridge.chrome(key: id.rawValue, custom: custom, random: random) else { return .frame }
        return ElevationChrome(dto)
    }

    public func shadow(_ level: Elevation) -> ShadowSpec? {
        switch level {
        case .flat, .hairline: nil
        case .raised: ShadowSpec(dy: Self.raisedDy, blur: Self.raisedBlur, spread: Self.raisedSpread, color: shadowRaised)
        case .floating: ShadowSpec(dy: Self.floatingDy, blur: Self.floatingBlur, spread: Self.floatingSpread, color: shadowFloating)
        }
    }

    public func ring(_ level: Elevation) -> (width: CGFloat, color: RGBA)? {
        switch level {
        case .flat, .raised: nil
        case .hairline, .floating: (Self.hairlineWidth, hairline)
        }
    }
}

private struct ElevationChromeKey: EnvironmentKey {
    static let defaultValue = ElevationChrome.frame
}

extension EnvironmentValues {
    public var elevationChrome: ElevationChrome {
        get { self[ElevationChromeKey.self] }
        set { self[ElevationChromeKey.self] = newValue }
    }
}

struct ChromeShadow: ViewModifier {
    let spec: ShadowSpec?

    func body(content: Content) -> some View {
        if let spec {
            content.shadow(color: spec.color.color, radius: spec.radius, y: spec.dy)
        } else {
            content
        }
    }
}

public struct ChromeElevationModifier: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.elevationChrome) private var chrome
    let surface: Surface
    let elevation: Elevation
    let radius: CGFloat

    public init(surface: Surface, elevation: Elevation, radius: CGFloat) {
        self.surface = surface
        self.elevation = elevation
        self.radius = radius
    }

    public func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        let ring = chrome.ring(elevation)
        content
            .background(surface.rgba(theme.palette).color, in: shape)
            .overlay {
                if let ring { shape.strokeBorder(ring.color.color, lineWidth: ring.width) }
            }
            .clipShape(shape)
            .modifier(ChromeShadow(spec: chrome.shadow(elevation)))
    }
}

extension View {
    public func chromeElevation(_ e: Elevation, surface: Surface = .raised, radius: CGFloat = Radius.card) -> some View {
        modifier(ChromeElevationModifier(surface: surface, elevation: e, radius: radius))
    }
}
