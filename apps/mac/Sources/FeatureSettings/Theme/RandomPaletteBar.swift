import SwiftUI
import OrreryBridge
import OrreryUI

struct RandomPaletteBar: View {
    @Bindable var theme: ThemeStore

    var body: some View {
        let r = theme.random
        let dark = theme.id.variant.isDark
        Panel(surface: .sunken, padding: Space.xl) {
            VStack(alignment: .leading, spacing: Space.md) {
                HStack(spacing: Space.md) {
                    KitButton(L.s("mist.random.reshuffle"), icon: .refresh, id: "random-reshuffle") { theme.reshuffleRandom() }
                    KitButton(L.s(r.held ? "mist.random.kept" : "mist.random.keep"), icon: .pin, disabled: r.held, id: "random-keep") { theme.holdRandom() }
                }
                .accessibilityElement(children: .contain)
                KitText(L.s(r.held ? "mist.random.held" : "mist.random.rolling"), .small, tone: .secondary)
                if !r.pins.isEmpty {
                    KitText(L.s("mist.random.pins").uppercased(), .label, tone: .tertiary)
                    HStack(spacing: Space.md) {
                        ForEach(Array(r.pins.enumerated()), id: \.element.seed) { i, pin in
                            PinChip(index: i + 1, pin: pin, dark: dark, on: r.seed == pin.seed, pick: { theme.pickRandom(pin.seed) }, drop: { theme.dropRandom(pin.seed) })
                        }
                    }
                }
            }
        }
        .kitID("panel", "random-palette")
    }
}

struct PinChip: View {
    @Environment(ThemeStore.self) private var theme
    let index: Int
    let pin: RandomPinDto
    let dark: Bool
    let on: Bool
    let pick: () -> Void
    let drop: () -> Void

    private func color(_ hex: String) -> Color { HSVColor(hex: hex)?.swatch ?? .clear }

    var body: some View {
        let p = theme.palette
        let canvas = dark ? pin.canvasDark : pin.canvasLight
        let accent = dark ? pin.accentDark : pin.accentLight
        HStack(spacing: Space.xs) {
            Button(action: pick) {
                ZStack {
                    Circle().fill(color(canvas))
                    Circle().fill(color(accent)).frame(width: Size.pinPip, height: Size.pinPip)
                }
                .frame(width: Size.button, height: Size.button)
                .overlay(Circle().strokeBorder(on ? p.accent.color : p.line2.color, lineWidth: on ? Size.focusRing : Size.seam))
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .accessibilityLabel(L.f("mist.random.pin", index))
            .accessibilityAddTraits(on ? .isSelected : [])
            .kitID("button", "random-pin-\(index)")
            IconButton(.close, label: L.f("mist.random.drop", index), id: "random-drop-\(index)", action: drop)
        }
    }
}
