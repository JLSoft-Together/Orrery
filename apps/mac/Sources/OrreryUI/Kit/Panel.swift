import SwiftUI

public struct Panel<Content: View>: View {
    @Environment(ThemeStore.self) private var theme
    let surface: Surface
    let elevation: Elevation
    let radius: CGFloat
    let padding: CGFloat
    let content: Content

    public init(surface: Surface = .raised, elevation: Elevation = .hairline, radius: CGFloat = Radius.card, padding: CGFloat = Space.xl, @ViewBuilder content: () -> Content) {
        self.surface = surface
        self.elevation = elevation
        self.radius = radius
        self.padding = padding
        self.content = content()
    }

    public var body: some View {
        content
            .padding(padding)
            .modifier(ElevationModifier(surface: surface, elevation: elevation, radius: radius))
    }
}

public struct ElevationModifier: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    let surface: Surface
    let elevation: Elevation
    let radius: CGFloat

    public init(surface: Surface, elevation: Elevation, radius: CGFloat) {
        self.surface = surface
        self.elevation = elevation
        self.radius = radius
    }

    public func body(content: Content) -> some View {
        let p = theme.palette
        let shape = RoundedRectangle(cornerRadius: radius, style: .continuous)
        let (shadow, blur, y): (Color, CGFloat, CGFloat) = {
            switch elevation {
            case .flat, .hairline: (.clear, 0, 0)
            case .raised: (p.shadowSmall, 1, 1)
            case .floating: (p.shadowFloating, 18, 10)
            }
        }()
        content
            .background(surface.rgba(p).color, in: shape)
            .overlay(shape.strokeBorder((elevation == .flat ? RGBA(0, alpha: 0) : (elevation == .hairline ? p.line : p.line2)).color))
            .clipShape(shape)
            .shadow(color: shadow, radius: blur, y: y)
    }
}

extension View {
    public func elevation(_ e: Elevation, surface: Surface = .raised, radius: CGFloat = Radius.card) -> some View {
        modifier(ElevationModifier(surface: surface, elevation: e, radius: radius))
    }

    public func hairline(_ edge: Edge) -> some View {
        modifier(HairlineModifier(edge: edge))
    }
}

struct HairlineModifier: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    let edge: Edge

    func body(content: Content) -> some View {
        let alignment: Alignment = switch edge {
        case .top: .top
        case .bottom: .bottom
        case .leading: .leading
        case .trailing: .trailing
        }
        content.overlay(alignment: alignment) {
            if edge == .top || edge == .bottom {
                Rectangle().fill(theme.palette.line.color).frame(height: Size.seam)
            } else {
                Rectangle().fill(theme.palette.line.color).frame(width: Size.seam)
            }
        }
    }
}

public struct Hairline: View {
    @Environment(ThemeStore.self) private var theme
    let vertical: Bool
    let length: CGFloat?

    public init(vertical: Bool = false, length: CGFloat? = nil) {
        self.vertical = vertical
        self.length = length
    }

    public var body: some View {
        Rectangle()
            .fill(theme.palette.line.color)
            .frame(width: vertical ? Size.seam : length, height: vertical ? length : Size.seam)
    }
}
