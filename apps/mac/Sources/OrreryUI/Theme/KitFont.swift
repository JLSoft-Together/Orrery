import SwiftUI

extension RGBA {
    public static let clear = RGBA(0, alpha: 0)
}

extension Dim.GitLane {
    public static func rgba(_ color: Int, dark isDark: Bool) -> RGBA {
        RGBA(hex(color, dark: isDark))
    }
}

extension View {
    public func kitFont(_ style: TypeStyle, mono: Bool = false) -> some View {
        font(mono ? style.font.monospaced() : style.font)
    }

    public func kitFont(size: CGFloat, weight: Font.Weight = .regular) -> some View {
        font(.system(size: size, weight: weight))
    }
}
