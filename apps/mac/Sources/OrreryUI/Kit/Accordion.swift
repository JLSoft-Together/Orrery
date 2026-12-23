import SwiftUI

public struct KitAccordion<Content: View>: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let title: String
    let id: String
    @Binding var isExpanded: Bool
    let content: Content

    public init(_ title: String, id: String, isExpanded: Binding<Bool>, @ViewBuilder content: () -> Content) {
        self.title = title
        self.id = id
        self._isExpanded = isExpanded
        self.content = content()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Button { isExpanded.toggle() } label: {
                HStack(spacing: Space.md) {
                    KitIcon(isExpanded ? .chevronDown : .chevronRight, size: .xs, tone: .tertiary)
                    KitText(title, .bodyStrong).frame(maxWidth: .infinity, alignment: .leading)
                }
                .padding(.horizontal, Space.lg)
                .frame(height: Size.row)
                .background(hovering ? theme.palette.hover.color : Color.clear)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .dialogStop(outline: KitShape.control) { isExpanded.toggle() }
            .onHover { hovering = $0 }
            .kitID("accordion", id, part: "head")
            .accessibilityLabel(title)
            .accessibilityValue(isExpanded ? L.s("control.expanded") : L.s("control.collapsed"))
            .accessibilityAddTraits(.isButton)
            if isExpanded {
                content
                    .padding(.horizontal, Space.lg)
                    .padding(.vertical, Space.md)
                    .accessibilityElement(children: .contain)
                    .kitID("accordion", id, part: "body")
            }
        }
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
        .kitID("accordion", id)
    }
}
