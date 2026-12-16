import SwiftUI
import OrreryBridge
import OrreryUI

struct ThemeColorRow: View {
    @Environment(ThemeStore.self) private var theme
    let id: String
    let title: String
    let detail: String
    let hex: String
    var disabled = false
    let set: (String) -> Void
    let commit: (String) -> Void
    @State private var open = false
    @State private var color: HSVColor

    init(id: String, title: String, detail: String, hex: String, disabled: Bool = false, set: @escaping (String) -> Void, commit: @escaping (String) -> Void) {
        self.id = id
        self.title = title
        self.detail = detail
        self.hex = hex
        self.disabled = disabled
        self.set = set
        self.commit = commit
        _color = State(initialValue: HSVColor(hex: hex) ?? HSVColor(h: 0, s: 0, v: 0))
    }

    var body: some View {
        let p = theme.palette
        SettingsRow(title, detail: detail) {
            HStack(spacing: Space.md) {
                KitText(hex, .mono, tone: .secondary)
                Button { open.toggle() } label: {
                    KitShape.tag.fill(color.swatch).frame(width: Size.button, height: Size.button)
                        .overlay(KitShape.tag.strokeBorder(p.line2.color))
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
                .disabled(disabled)
                .opacity(disabled ? 0.4 : 1)
                .accessibilityLabel(L.f("themeColor.change", title, hex))
                .kitID("button", "custom-theme-\(id)")
                .popover(isPresented: $open, arrowEdge: .trailing) {
                    KitColorPicker(title, id: "custom-theme-\(id)", color: $color).padding(Space.xl)
                }
            }
        }
        .onChange(of: color) { _, c in if c.hex != hex { set(c.hex) } }
        .onChange(of: hex) { _, h in if let c = HSVColor(hex: h), c.hex != color.hex { color = c } }
        .onChange(of: open) { _, o in if !o { commit(color.hex) } }
    }
}

struct CustomThemeBuilder: View {
    @Bindable var theme: ThemeStore

    var body: some View {
        let c = theme.custom
        let adjusted = theme.id.variant.isDark ? c.adjustedDark : c.adjustedLight
        Panel(surface: .sunken, padding: Space.xl) {
            VStack(alignment: .leading, spacing: Space.md) {
                HStack(spacing: Space.md) {
                    KitText(L.s("mist.custom.title"), .bodyStrong).frame(maxWidth: .infinity, alignment: .leading)
                    if adjusted { Chip(L.s("mist.custom.adjusted"), icon: .info, tone: .status(.waiting), id: "custom-theme-adjusted") }
                }
                InlineNote(L.s("mist.custom.hint"), tone: .tertiary)
                ThemeColorRow(id: "accent", title: L.s("mist.custom.accent"), detail: L.s("mist.custom.accentHint"), hex: c.accent, set: { theme.editCustom(accent: $0) }, commit: theme.commitCustom)
                SettingsRow(L.s("mist.custom.autoGlow"), detail: L.s("mist.custom.autoGlowHint")) {
                    KitToggle(L.s("mist.custom.autoGlow"), id: "custom-theme-autoglow", isOn: Binding(get: { c.autoGlow }, set: { on in
                        if on { theme.editCustom(autoGlow: true) } else { theme.editCustom(glowA: c.glowA, glowB: c.glowB, autoGlow: false) }
                    }))
                }
                ThemeColorRow(id: "glowA", title: L.s("mist.custom.glowA"), detail: L.s("mist.custom.glowHint"), hex: c.glowA, disabled: c.autoGlow, set: { theme.editCustom(glowA: $0) }, commit: theme.commitCustom)
                ThemeColorRow(id: "glowB", title: L.s("mist.custom.glowB"), detail: L.s("mist.custom.glowHint"), hex: c.glowB, disabled: c.autoGlow, set: { theme.editCustom(glowB: $0) }, commit: theme.commitCustom)
                ThemeColorRow(id: "tint", title: L.s("mist.custom.tint"), detail: L.s("mist.custom.tintHint"), hex: c.tint, set: { theme.editCustom(tint: $0) }, commit: theme.commitCustom)
                HStack(spacing: Space.md) {
                    KitMenuButton(L.s("mist.custom.seed"), icon: .theme, entries: AppearanceBridge.paletteSeeds().map { seed in
                        MenuEntry(id: seed.id, title: seed.id, icon: seed.id == c.seed ? .done : .idle) { theme.resetCustom(seed: seed.id) }
                    })
                    KitButton(L.s("mist.custom.reset"), icon: .undo, id: "custom-theme-reset") { theme.resetCustom() }
                }
                .accessibilityElement(children: .contain)
            }
        }
        .kitID("panel", "custom-theme")
    }
}
