import SwiftUI

public struct Chip: View {
    @Environment(ThemeStore.self) private var theme
    let text: String
    let icon: Icon?
    let tone: Tone
    let mono: Bool

    public init(_ text: String, icon: Icon? = nil, tone: Tone = .secondary, mono: Bool = false) {
        self.text = text
        self.icon = icon
        self.tone = tone
        self.mono = mono
    }

    public var body: some View {
        let p = theme.palette
        HStack(spacing: Space.xs) {
            if let icon { KitIcon(icon, size: .sm, tone: tone) }
            KitText(text, mono ? .monoSmall : .small, tone: tone)
        }
        .padding(.horizontal, Space.md)
        .frame(height: Size.chip)
        .background(p.raised.color, in: Capsule())
        .overlay(Capsule().strokeBorder(p.line2.color))
        .fixedSize()
    }
}

public struct Tag: View {
    @Environment(ThemeStore.self) private var theme
    let text: String
    let tone: Tone
    let mono: Bool

    public init(_ text: String, tone: Tone = .tertiary, mono: Bool = false) {
        self.text = text
        self.tone = tone
        self.mono = mono
    }

    public var body: some View {
        let border = tone == .tertiary ? theme.palette.line : tone.rgba(theme.palette).with(alpha: 0.6)
        KitText(text, mono ? .monoSmall : .caption, tone: tone)
            .padding(.horizontal, Space.xs)
            .frame(minWidth: Size.tag, minHeight: Size.tag, maxHeight: Size.tag)
            .overlay(RoundedRectangle(cornerRadius: Radius.tag).strokeBorder(border.color))
            .fixedSize()
    }
}

public struct CountBadge: View {
    @Environment(ThemeStore.self) private var theme
    let count: Int

    public init(_ count: Int) {
        self.count = count
    }

    public var body: some View {
        let p = theme.palette
        Text("\(count)")
            .font(TypeStyle.smallStrong.font)
            .monospacedDigit()
            .foregroundStyle((p.isDark ? p.canvas : p.surface).color)
            .padding(.horizontal, Space.sm)
            .frame(minWidth: Size.kbd, minHeight: Size.kbd)
            .background(p.waiting.color, in: Capsule())
    }
}

public struct KeyHint: View {
    @Environment(ThemeStore.self) private var theme
    let keys: String

    public init(_ keys: String) {
        self.keys = keys
    }

    public init(_ shortcut: Shortcut) {
        self.keys = shortcut.display
    }

    public var body: some View {
        let p = theme.palette
        KitText(keys, .monoSmall, tone: .secondary)
            .padding(.horizontal, Space.sm)
            .frame(height: Size.kbd)
            .background(p.surface.color, in: RoundedRectangle(cornerRadius: Radius.tag))
            .overlay(RoundedRectangle(cornerRadius: Radius.tag).strokeBorder(p.line2.color))
            .fixedSize()
    }
}

public struct Meter: View {
    @Environment(ThemeStore.self) private var theme
    let fraction: Double
    let tone: Tone

    public init(fraction: Double, tone: Tone) {
        self.fraction = min(max(fraction, 0), 1)
        self.tone = tone
    }

    public var body: some View {
        let p = theme.palette
        ZStack(alignment: .leading) {
            Capsule().fill(p.line2.color)
            Capsule().fill(tone.rgba(p).color).frame(width: Size.meter * CGFloat(fraction))
        }
        .frame(width: Size.meter, height: Size.meterHeight)
        .accessibilityValue("\(Int((fraction * 100).rounded()))%")
    }
}
