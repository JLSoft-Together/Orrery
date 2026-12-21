import SwiftUI

public enum MenuCursor {
    public static func step(_ current: Int?, by delta: Int, enabled: [Bool]) -> Int? {
        let n = enabled.count
        guard n > 0, enabled.contains(true) else { return nil }
        var i = current ?? (delta > 0 ? -1 : n)
        for _ in 0..<n {
            i = ((i + delta) % n + n) % n
            if enabled[i] { return i }
        }
        return nil
    }
}

public struct KitMenuCard: View {
    @Environment(ThemeStore.self) private var theme
    @FocusState private var focused: Bool
    @State private var cursor: Int?
    let entries: [MenuEntry]
    let choose: (MenuEntry) -> Void
    let dismiss: (() -> Void)?

    public init(entries: [MenuEntry], dismiss: (() -> Void)? = nil, choose: @escaping (MenuEntry) -> Void = { $0.run() }) {
        self.entries = entries
        self.dismiss = dismiss
        self.choose = choose
    }

    public var body: some View {
        let p = theme.palette
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(entries.enumerated()), id: \.element.id) { index, e in
                if e.separatorBefore, e.id != entries.first?.id {
                    Rectangle().fill(p.line.color).frame(height: Size.seam)
                        .padding(.vertical, Dim.Menu.gap / 2)
                        .padding(.horizontal, Dim.Menu.ruleInset)
                }
                KitMenuRow(entry: e, highlighted: cursor == index) { choose(e) } hover: { on in
                    if on { cursor = index } else if cursor == index { cursor = nil }
                }
            }
        }
        .padding(Dim.Menu.pad)
        .frame(minWidth: Dim.Menu.minWidth, alignment: .leading)
        .fixedSize(horizontal: true, vertical: false)
        .background(RoundedRectangle(cornerRadius: Dim.Menu.radius, style: .continuous).fill(p.raised.color))
        .overlay(RoundedRectangle(cornerRadius: Dim.Menu.radius, style: .continuous).strokeBorder(p.line.color, lineWidth: Size.seam))
        .focusable()
        .focused($focused)
        .focusEffectDisabled()
        .onAppear { focused = true }
        .onKeyPress(.downArrow) { move(1) }
        .onKeyPress(.upArrow) { move(-1) }
        .onKeyPress(.return) { activate() }
        .onKeyPress(.escape) {
            guard let dismiss else { return .ignored }
            dismiss()
            return .handled
        }
        .accessibilityElement(children: .contain)
        .kitID("menu", "card")
    }

    private func move(_ delta: Int) -> KeyPress.Result {
        cursor = MenuCursor.step(cursor, by: delta, enabled: entries.map { !$0.disabled })
        return .handled
    }

    private func activate() -> KeyPress.Result {
        guard let i = cursor, entries.indices.contains(i), !entries[i].disabled else { return .ignored }
        choose(entries[i])
        return .handled
    }
}

struct KitMenuRow: View {
    @Environment(ThemeStore.self) private var theme
    let entry: MenuEntry
    var highlighted = false
    let action: () -> Void
    var hover: (Bool) -> Void = { _ in }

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
                if entry.checked == true { KitIcon(.check, size: .sm, tone: .accent) }
                if let s = entry.shortcut { KitText(s.display, .monoSmall, tone: .tertiary) }
            }
            .padding(.horizontal, Dim.Menu.rowPadX)
            .frame(height: Dim.Menu.row)
            .background(RoundedRectangle(cornerRadius: Dim.Menu.rowRadius, style: .continuous).fill(highlighted && !entry.disabled ? p.ink.with(alpha: Dim.Tint.menuHover(dark: p.isDark)).color : Color.clear))
            .opacity(entry.disabled ? Dim.Menu.disabled : 1)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .disabled(entry.disabled)
        .onHover(perform: hover)
        .accessibilityLabel(entry.title)
        .kitID("menu", entry.id)
    }
}
