import SwiftUI

public enum ShellCardInsets {
    public static func make(railShown: Bool, statusShown: Bool, sideShown: Bool = false) -> EdgeInsets {
        EdgeInsets(
            top: 0,
            leading: railShown ? 0 : Dim.Frame.pad,
            bottom: statusShown ? 0 : Dim.Frame.pad,
            trailing: sideShown ? 0 : Dim.Frame.pad
        )
    }
}

private struct ShellCardModifier: ViewModifier {
    @Environment(ThemeStore.self) private var theme
    let insets: EdgeInsets

    func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: Dim.Frame.cardRadius, style: .continuous)
        content
            .background { SkyBackdrop() }
            .kitSurface(.canvas)
            .clipShape(shape)
            .overlay { shape.strokeBorder(theme.palette.line.color, lineWidth: Dim.Frame.cardLine) }
            .padding(insets)
    }
}

extension View {
    public func shellCard(railShown: Bool, statusShown: Bool, sideShown: Bool = false) -> some View {
        modifier(ShellCardModifier(insets: ShellCardInsets.make(railShown: railShown, statusShown: statusShown, sideShown: sideShown)))
    }
}
