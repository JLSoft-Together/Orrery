import SwiftUI
import OrreryBridge
import OrreryUI

struct PaletteCardView: View {
    @Environment(ThemeStore.self) private var theme
    let card: ThemeCard
    let tokens: TokensDto
    let active: Bool
    let pick: () -> Void

    private var title: String {
        if let key = ThemeCatalog.variant(card.keys[0])?.nameKey, !key.isEmpty, L.has(key) { return L.s(key) }
        return ThemeCatalog.variant(card.keys[0])?.name ?? card.theme
    }

    private var detail: String? {
        let key = "mist.palette.desc.\(card.theme)"
        return L.has(key) ? L.s(key) : nil
    }

    var body: some View {
        let p = theme.palette
        Button(action: pick) {
            VStack(alignment: .leading, spacing: Space.md) {
                PaletteMini(tokens: tokens, stars: card.stars)
                HStack(spacing: Space.sm) {
                    KitText(title, .bodyStrong, lines: 1).frame(maxWidth: .infinity, alignment: .leading)
                    if active { KitIcon(.check, size: .xs, tone: .accent) }
                }
                if let detail { KitText(detail, .caption, tone: .secondary, lines: 2).frame(maxWidth: .infinity, alignment: .leading) }
            }
            .padding(Space.md)
            .frame(maxWidth: .infinity, alignment: .topLeading)
            .shapeChrome(KitShape.card, fill: active ? p.selected.over(p.surface) : p.surface, stroke: active ? p.accent : p.line)
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .accessibilityElement(children: .combine)
        .accessibilityLabel(title)
        .accessibilityAddTraits(active ? [.isButton, .isSelected] : .isButton)
        .kitID("row", "palette-\(card.theme)")
    }
}

struct PaletteGrid: View {
    @Bindable var theme: ThemeStore
    @Bindable var prefs: AppearancePrefs

    private func tokens(_ c: ThemeCard) -> TokensDto {
        let dark = theme.followSystem ? theme.systemDark : theme.id.variant.isDark
        let key = ThemePicker.cardKey(c, dark: dark)
        guard let id = ThemeId(rawValue: key) else { return theme.tokens }
        if c.kind == "generated" { return ThemeCatalog.resolve(id, custom: theme.customJson, random: theme.randomJson) }
        return ThemeCatalog.tokens(for: id)
    }

    private var cards: [ThemeCard] { prefs.viewAll || theme.id.variant.kind == "legacy" ? ThemePicker.cards : ThemePicker.mainCards }

    var body: some View {
        VStack(alignment: .leading, spacing: Space.xl) {
            LazyVGrid(columns: [GridItem(.adaptive(minimum: 168), spacing: Space.xl, alignment: .top)], alignment: .leading, spacing: Space.xl) {
                ForEach(ThemePicker.mainCards) { c in card(c) }
                if cards.count > ThemePicker.mainCards.count {
                    KitText(L.s("themeV96.legacyPalettes").uppercased(), .label, tone: .tertiary)
                        .gridCellColumns(1)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    ForEach(ThemePicker.legacyCards) { c in card(c) }
                }
            }
            .accessibilityElement(children: .contain)
            .accessibilityLabel(L.s("mist.settings.palette"))
            HStack(spacing: Space.md) {
                KitButton(L.s(prefs.viewAll ? "themeV96.viewLess" : "themeV96.viewAll"), icon: prefs.viewAll ? .chevronUp : .chevronDown, id: "palette-view-all") { prefs.viewAll.toggle() }
                if !prefs.viewAll { KitText(L.f("themeV96.moreCount", ThemePicker.legacyCards.count), .small, tone: .secondary) }
            }
            if theme.id.variant.theme == ThemePicker.customTheme { CustomThemeBuilder(theme: theme) }
            if theme.id.variant.theme == ThemePicker.randomTheme { RandomPaletteBar(theme: theme) }
        }
        .padding(.vertical, Space.md)
    }

    private func card(_ c: ThemeCard) -> some View {
        PaletteCardView(card: c, tokens: tokens(c), active: ThemePicker.isActive(c, current: theme.id)) { theme.pick(c) }
    }
}

extension L {
    static func has(_ key: String) -> Bool { s(key) != key }
}
