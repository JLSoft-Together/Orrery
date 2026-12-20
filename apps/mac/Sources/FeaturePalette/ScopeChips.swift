import SwiftUI
import OrreryUI

struct ScopeChips: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovered: String?
    let options: [(id: String, title: String)]
    @Binding var selection: String
    let id: String

    var body: some View {
        let p = theme.palette
        HStack(spacing: Dim.ScopeChip.gap) {
            ForEach(options, id: \.id) { o in
                let on = selection == o.id
                Button { selection = o.id } label: {
                    Text(o.title)
                        .font(TypeStyle.caption.font)
                        .foregroundStyle((on || hovered == o.id ? p.ink : p.ink2).color)
                        .lineLimit(1)
                        .fixedSize()
                        .padding(.horizontal, Dim.ScopeChip.padX)
                        .frame(height: Dim.ScopeChip.height)
                        .background(
                            RoundedRectangle(cornerRadius: Dim.ScopeChip.radius, style: .continuous)
                                .fill(on ? p.ink.with(alpha: Dim.Tint.menuHover(dark: p.isDark)).color : Color.clear)
                        )
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .onHover { hovered = $0 ? o.id : (hovered == o.id ? nil : hovered) }
                .accessibilityLabel(o.title)
                .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
                .kitID("segmented", id, part: o.id)
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(.isTabBar)
        .kitID("segmented", id)
    }
}
