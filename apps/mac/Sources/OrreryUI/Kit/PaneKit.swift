import SwiftUI

public struct PaneCard<Head: View, Body: View>: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.paneChrome) private var pane
    @Environment(\.elevationChrome) private var chrome
    let head: Head
    let content: Body

    public init(@ViewBuilder head: () -> Head, @ViewBuilder content: () -> Body) {
        self.head = head()
        self.content = content()
    }

    public var body: some View {
        let colors = PaneColors(chrome)
        let p = theme.palette
        VStack(spacing: 0) {
            head
                .padding(.horizontal, Space.lg)
                .frame(height: pane.headHeight)
                .frame(maxWidth: .infinity, alignment: .leading)
            Rectangle().fill(colors.seam.color).frame(height: pane.seamWidth)
            content.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
        }
        .background(p.raised.color, in: pane.card)
        .overlay(pane.card.strokeBorder(colors.border.color, lineWidth: pane.borderWidth))
        .clipShape(pane.card)
        .accessibilityElement(children: .contain)
        .kitID("pane", "card")
    }
}

public struct PanePillTab: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.paneChrome) private var pane
    @Environment(\.elevationChrome) private var chrome
    @State private var hovering = false
    let title: String
    let active: Bool
    let action: () -> Void

    public init(_ title: String, active: Bool = false, action: @escaping () -> Void = {}) {
        self.title = title
        self.active = active
        self.action = action
    }

    public var body: some View {
        let colors = PaneColors(chrome)
        let fill: RGBA? = active ? colors.tabActive : (hovering ? colors.tabHover : nil)
        Button(action: action) {
            KitText(title, .small, tone: active ? .primary : .secondary)
                .lineLimit(1)
                .padding(.horizontal, pane.tabPadX)
                .frame(height: pane.tabHeight)
                .background { if let fill { pane.pill.fill(fill.color) } }
                .overlay { if active { pane.pill.strokeBorder(colors.tabActiveAccent.color, lineWidth: pane.borderWidth) } }
                .contentShape(pane.pill)
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .onHover { hovering = $0 }
        .accessibilityAddTraits(active ? .isSelected : [])
        .kitID("pane-pill", title)
    }
}
