import SwiftUI

public struct Chip: View {
    @Environment(ThemeStore.self) private var theme
    let text: String
    let icon: Icon?
    let tone: Tone
    let mono: Bool
    let id: String?

    public init(_ text: String, icon: Icon? = nil, tone: Tone = .secondary, mono: Bool = false, id: String? = nil) {
        self.id = id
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
        .shapeChrome(Capsule(), fill: p.raised, stroke: p.line2)
        .fixedSize()
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(A11yText.joined(A11yText.tone(tone), text))
        .kitID("chip", id ?? text)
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
            .shapeChrome(KitShape.tag, fill: RGBA(0, alpha: 0), stroke: border)
            .fixedSize()
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(A11yText.joined(A11yText.tone(tone), text))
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
        Text(String(count))
            .font(TypeStyle.smallStrong.font)
            .monospacedDigit()
            .foregroundStyle((p.isDark ? p.canvas : p.surface).color)
            .padding(.horizontal, Space.sm)
            .frame(minWidth: Size.kbd, minHeight: Size.kbd)
            .background(p.waiting.color, in: Capsule())
            .typeTracked()
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(A11yText.count(count))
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
            .padding(.horizontal, Dim.Keycap.padX)
            .frame(minWidth: Dim.Keycap.minWidth, minHeight: Dim.Keycap.height, maxHeight: Dim.Keycap.height)
            .shapeChrome(RoundedRectangle(cornerRadius: Dim.Keycap.radius, style: .continuous), fill: p.surface, stroke: p.line2)
            .fixedSize()
    }
}

public struct Meter: View {
    @Environment(ThemeStore.self) private var theme
    let fraction: Double
    let tone: Tone
    let width: CGFloat

    public init(fraction: Double, tone: Tone, width: CGFloat = Size.meter) {
        self.fraction = min(max(fraction, 0), 1)
        self.tone = tone
        self.width = width
    }

    public var body: some View {
        let p = theme.palette
        ZStack(alignment: .leading) {
            Capsule().fill(p.line2.color)
            Capsule().fill(tone.rgba(p).color).frame(width: width * CGFloat(fraction))
        }
        .frame(width: width, height: Size.meterHeight)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L.s("kit.meter.label"))
        .accessibilityValue(A11yText.percent(fraction))
    }
}
