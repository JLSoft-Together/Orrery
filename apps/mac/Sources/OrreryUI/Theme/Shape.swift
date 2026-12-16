import SwiftUI
import OrreryBridge

public struct ThemeShape: Sendable, Equatable {
    public var radiusWindow: CGFloat
    public var radiusCard: CGFloat
    public var radiusControl: CGFloat
    public var radiusInner: CGFloat
    public var gapShell: CGFloat
    public var paneRingWidth: CGFloat
    public var row: CGFloat
    public var tab: CGFloat
    public var paneHead: CGFloat
    public var labelMono: Bool
    public var labelUpper: Bool
    public var labelTrackingEm: CGFloat
    public var cardShadow: [ShadowLayer]?

    public init(_ dto: ShapeDto) {
        let own = dto.cardShadow != nil
        radiusWindow = own ? CGFloat(dto.radiusWindow) : Radius.dialog
        radiusCard = own ? CGFloat(dto.radiusCard) : Radius.card
        radiusControl = own ? CGFloat(dto.radiusControl) : Radius.control
        radiusInner = own ? CGFloat(dto.radiusInner) : Radius.control - Space.xxs
        gapShell = CGFloat(dto.gapShell)
        paneRingWidth = CGFloat(dto.paneRingW)
        row = CGFloat(dto.row)
        tab = CGFloat(dto.tab)
        paneHead = CGFloat(dto.paneHead)
        labelMono = dto.labelMono
        labelUpper = dto.labelUpper
        labelTrackingEm = CGFloat(dto.labelTrackingMilliEm) / 1000
        cardShadow = dto.cardShadow.map(ShadowCss.parse)
    }

    public static let frame = ThemeShape(ThemeBridge.shape(key: "orrery-dark"))

    public var card: RoundedRectangle { RoundedRectangle(cornerRadius: radiusCard, style: .continuous) }
    public var control: RoundedRectangle { RoundedRectangle(cornerRadius: radiusControl, style: .continuous) }
    public var inner: RoundedRectangle { RoundedRectangle(cornerRadius: radiusInner, style: .continuous) }
    public var usesFrameShadow: Bool { cardShadow == nil }
}

private struct ShapeKey: EnvironmentKey {
    static let defaultValue = ThemeShape.frame
}

extension EnvironmentValues {
    public var shape: ThemeShape {
        get { self[ShapeKey.self] }
        set { self[ShapeKey.self] = newValue }
    }
}

public struct ShapeCardModifier: ViewModifier {
    @Environment(\.shape) private var shape
    @Environment(ThemeStore.self) private var theme
    let fill: RGBA
    let stroke: RGBA
    let lineWidth: CGFloat
    let forceStroke: Bool

    public init(fill: RGBA, stroke: RGBA, lineWidth: CGFloat = Size.seam, forceStroke: Bool = false) {
        self.fill = fill
        self.stroke = stroke
        self.lineWidth = lineWidth
        self.forceStroke = forceStroke
    }

    public func body(content: Content) -> some View {
        let outline = shape.card
        let layers = shape.cardShadow ?? []
        let p = theme.palette
        let own = !layers.isEmpty
        content
            .background(fill.color, in: outline)
            .overlay(outline.strokeBorder(stroke.color, lineWidth: lineWidth).opacity(own && !forceStroke ? 0 : 1))
            .overlay {
                ForEach(Array(layers.filter(\.isRing).enumerated()), id: \.offset) { _, l in
                    outline.strokeBorder(l.color.color, lineWidth: l.spread)
                }
            }
            .modifier(ShadowLayers(layers: layers.filter { !$0.isRing }, fallback: own ? nil : p.shadowSmall))
    }
}

struct ShadowLayers: ViewModifier {
    let layers: [ShadowLayer]
    let fallback: Color?

    func body(content: Content) -> some View {
        if let fallback {
            content.shadow(color: fallback, radius: 1, y: 1)
        } else {
            layers.reduce(AnyView(content)) { view, l in
                AnyView(view.shadow(color: l.color.color, radius: l.blur / 2, x: l.x, y: l.y))
            }
        }
    }
}

public struct ShapeLabelModifier: ViewModifier {
    @Environment(\.shape) private var shape

    public func body(content: Content) -> some View {
        content
            .textCase(shape.labelUpper ? .uppercase : nil)
            .tracking(shape.labelTrackingEm * 11)
            .monospaced(shape.labelMono)
    }
}

extension View {
    public func shapeCard(fill: RGBA, stroke: RGBA, lineWidth: CGFloat = Size.seam) -> some View {
        modifier(ShapeCardModifier(fill: fill, stroke: stroke, lineWidth: lineWidth))
    }

    public func shapeLabel() -> some View { modifier(ShapeLabelModifier()) }
}
