import SwiftUI

public enum KitShape {
    public static var control: RoundedRectangle { RoundedRectangle(cornerRadius: Radius.control, style: .continuous) }
    public static var tag: RoundedRectangle { RoundedRectangle(cornerRadius: Radius.tag, style: .continuous) }
    public static var card: RoundedRectangle { RoundedRectangle(cornerRadius: Radius.card, style: .continuous) }
    public static var inner: RoundedRectangle { RoundedRectangle(cornerRadius: Radius.control - Space.xxs, style: .continuous) }
}

public struct ShapeChrome<S: InsettableShape>: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    let shape: S
    let fill: RGBA
    let stroke: RGBA
    let focused: Bool

    public init(_ shape: S, fill: RGBA, stroke: RGBA = RGBA(0, alpha: 0), focused: Bool = false) {
        self.shape = shape
        self.fill = fill
        self.stroke = stroke
        self.focused = focused
    }

    public func body(content: Content) -> some View {
        content
            .background(shape.fill(fill.color))
            .overlay(shape.strokeBorder(stroke.color, lineWidth: Size.seam))
            .overlay {
                if focused { shape.strokeBorder(theme.palette.accent.color, lineWidth: Size.focusRing) }
            }
            .clipShape(shape)
            .contentShape(shape)
    }
}

extension View {
    public func shapeChrome<S: InsettableShape>(_ shape: S, fill: RGBA, stroke: RGBA = RGBA(0, alpha: 0), focused: Bool = false) -> some View {
        modifier(ShapeChrome(shape, fill: fill, stroke: stroke, focused: focused))
    }
}
