import SwiftUI

public struct KitMenuCard: View {
    @Environment(ThemeStore.self) private var theme
    let entries: [MenuEntry]
    let choose: (MenuEntry) -> Void

    public init(entries: [MenuEntry], choose: @escaping (MenuEntry) -> Void = { $0.run() }) {
        self.entries = entries
        self.choose = choose
    }

    public var body: some View {
        let p = theme.palette
        VStack(alignment: .leading, spacing: 0) {
            ForEach(entries) { e in
                if e.separatorBefore, e.id != entries.first?.id {
                    Rectangle().fill(p.line.color).frame(height: Size.seam)
                        .padding(.vertical, Dim.Menu.gap / 2)
                        .padding(.horizontal, Dim.Menu.ruleInset)
                }
                KitMenuRow(entry: e) { choose(e) }
            }
        }
        .padding(Dim.Menu.pad)
        .frame(minWidth: Dim.Menu.minWidth, alignment: .leading)
        .fixedSize(horizontal: true, vertical: false)
        .background(RoundedRectangle(cornerRadius: Dim.Menu.radius, style: .continuous).fill(p.raised.color))
        .overlay(RoundedRectangle(cornerRadius: Dim.Menu.radius, style: .continuous).strokeBorder(p.line.color, lineWidth: Size.seam))
        .accessibilityElement(children: .contain)
        .kitID("menu", "card")
    }
}

struct KitMenuRow: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let entry: MenuEntry
    let action: () -> Void

    var body: some View {
        let p = theme.palette
        let tone: Tone = entry.destructive ? .status(.error) : .primary
        Button(action: action) {
            HStack(spacing: Dim.Button.gap) {
                Image(systemName: entry.icon.rawValue)
                    .font(.system(size: Dim.Menu.icon * 0.8, weight: .regular))
                    .frame(width: Dim.Menu.icon, height: Dim.Menu.icon)
                    .foregroundStyle(tone.rgba(p).color)
                Text(entry.title)
                    .font(.system(size: Dim.Menu.rowText))
                    .foregroundStyle(tone.rgba(p).color)
                    .lineLimit(1)
                Spacer(minLength: Space.xl)
                if let s = entry.shortcut { KitText(s.display, .monoSmall, tone: .tertiary) }
            }
            .padding(.horizontal, Dim.Menu.rowPadX)
            .frame(height: Dim.Menu.row)
            .background(RoundedRectangle(cornerRadius: Dim.Menu.rowRadius, style: .continuous).fill(hovering && !entry.disabled ? p.ink.with(alpha: Dim.Tint.menuHover(dark: p.isDark)).color : Color.clear))
            .opacity(entry.disabled ? Dim.Menu.disabled : 1)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .disabled(entry.disabled)
        .onHover { hovering = $0 }
        .accessibilityLabel(entry.title)
        .kitID("menu", entry.id)
    }
}
