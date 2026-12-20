import SwiftUI
import OrreryUI

struct ScopeChips: View {
    let options: [(id: String, title: String)]
    @Binding var selection: String
    let id: String

    var body: some View {
        HStack(spacing: Dim.ScopeChip.gap) {
            ForEach(options, id: \.id) { o in
                ScopeChip(title: o.title, on: selection == o.id) { selection = o.id }
                    .kitID("segmented", id, part: o.id)
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(.isTabBar)
        .kitID("segmented", id)
    }
}

struct ScopeChip: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isFocused) private var focused
    @State private var hovering = false
    let title: String
    let on: Bool
    let action: () -> Void

    var body: some View {
        let p = theme.palette
        Button(action: action) {
            Text(title)
                .kitFont(.caption)
                .foregroundStyle((on || hovering ? p.ink : p.ink2).color)
                .lineLimit(1)
                .truncationMode(.tail)
                .padding(.horizontal, Dim.ScopeChip.padX)
                .frame(height: Dim.ScopeChip.height)
                .background(
                    RoundedRectangle(cornerRadius: Dim.ScopeChip.radius, style: .continuous)
                        .fill(on ? p.ink.with(alpha: Dim.Tint.menuHover(dark: p.isDark)).color : Color.clear)
                )
                .overlay {
                    if focused {
                        RoundedRectangle(cornerRadius: Dim.ScopeChip.radius, style: .continuous)
                            .strokeBorder(p.accent.color, lineWidth: Dim.Button.ring / 2)
                    }
                }
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable()
        .onHover { hovering = $0 }
        .accessibilityLabel(title)
        .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
    }
}
