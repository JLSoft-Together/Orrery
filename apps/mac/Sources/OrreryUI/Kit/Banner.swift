import SwiftUI

public struct Banner<Content: View, Actions: View>: View {
    @Environment(ThemeStore.self) private var theme
    let icon: Icon
    let tone: Tone
    let title: String
    let close: (() -> Void)?
    let content: Content
    let actions: Actions
    var titleLines: Int? = 1

    public init(
        _ icon: Icon, title: String, tone: Tone = .accent, close: (() -> Void)? = nil,
        @ViewBuilder content: () -> Content, @ViewBuilder actions: () -> Actions
    ) {
        self.icon = icon
        self.title = title
        self.tone = tone
        self.close = close
        self.content = content()
        self.actions = actions()
    }

    public func wrappingTitle() -> Banner {
        var copy = self
        copy.titleLines = nil
        return copy
    }

    public var body: some View {
        let p = theme.palette
        let tint = tone.rgba(p)
        HStack(alignment: .center, spacing: Space.md) {
            KitIcon(icon, size: .lg, tone: tone)
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(title, .smallStrong, lines: titleLines)
                content
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            actions
            if let close { IconButton(.close, label: L.s("banner.close"), size: .sm, action: close).kitID("banner", title, part: "close") }
        }
        .padding(.horizontal, Space.xl)
        .padding(.vertical, Space.md)
        .shapeChrome(KitShape.card, fill: tint.with(alpha: p.isDark ? 0.14 : 0.08), stroke: tint.with(alpha: 0.45))
        .accessibilityElement(children: .contain)
        .toneA11y(tone)
        .kitID("banner", title)
        .onAppear { if A11yText.announces(tone) { A11yAnnounce.post(A11yText.tone(tone), title) } }
    }
}

extension Banner where Content == EmptyView {
    public init(_ icon: Icon, title: String, tone: Tone = .accent, close: (() -> Void)? = nil, @ViewBuilder actions: () -> Actions) {
        self.init(icon, title: title, tone: tone, close: close, content: { EmptyView() }, actions: actions)
    }
}

public struct VerticalLabel: View {
    let text: String
    let count: Int
    let tone: Tone

    public init(_ text: String, count: Int, tone: Tone = .secondary) {
        self.text = text
        self.count = count
        self.tone = tone
    }

    public var body: some View {
        VStack(spacing: Space.md) {
            KitText(String(count), .smallStrong, tone: tone).monospacedDigit()
            KitText(text, .small, tone: tone)
                .fixedSize()
                .rotationEffect(.degrees(90))
                .frame(width: Size.boardStrip)
                .frame(maxHeight: .infinity, alignment: .top)
                .padding(.top, Space.x4)
        }
        .padding(.vertical, Space.md)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel([text, String(count)].joined(separator: ", "))
    }
}
