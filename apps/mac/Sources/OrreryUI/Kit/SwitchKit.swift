import SwiftUI

enum CheckBoxShape {
    static var shape: RoundedRectangle { RoundedRectangle(cornerRadius: Dim.Toggle.checkRadius, style: .continuous) }
}

struct RadioMark: View {
    let on: Bool
    let ring: RGBA
    let dot: RGBA

    var body: some View {
        ZStack {
            Circle().strokeBorder(ring.color, lineWidth: on ? 1.5 : 1)
            if on { Circle().fill(dot.color).frame(width: Size.dot, height: Size.dot) }
        }
        .frame(width: Dim.Toggle.radio, height: Dim.Toggle.radio)
        .accessibilityHidden(true)
    }
}

public struct KitSwitch: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isEnabled) private var enabled
    @Environment(\.isFocused) private var focused
    @State private var hovering = false
    let label: String
    let id: String
    let metrics: KitSwitchMetrics
    @Binding var isOn: Bool

    public init(_ label: String, id: String, compact: Bool = false, isOn: Binding<Bool>) {
        self.label = label
        self.id = id
        self.metrics = KitSwitchMetrics(compact: compact)
        self._isOn = isOn
    }

    private func flip() {
        var model = ToggleModel(.sw, isOn ? .on : .off, disabled: !enabled)
        if model.toggle() { isOn = model.isOn }
    }

    public var body: some View {
        let p = theme.palette
        let m = metrics
        Button(action: flip) {
            ZStack(alignment: .leading) {
                Capsule().fill(isOn ? p.ink.color : p.ink2.with(alpha: Dim.Toggle.off).color)
                Circle()
                    .fill(p.canvas.color)
                    .frame(width: m.knob, height: m.knob)
                    .offset(x: m.inset + (isOn ? m.travel : 0))
            }
            .frame(width: m.width, height: m.height)
            .overlay { if focused { Capsule().strokeBorder(p.accent.color, lineWidth: Size.focusRing) } }
            .opacity(enabled ? 1 : Dim.Button.disabled)
            .animation(theme.motion == .full ? .easeOut(duration: Dim.Timing.seconds(Dim.Timing.colorMs)) : nil, value: isOn)
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable(enabled, outline: Capsule(), press: flip)
        .onHover { hovering = $0 }
        .kitID("switch", id)
        .accessibilityLabel(label)
        .accessibilityValue(KitCheckbox.value(isOn ? .on : .off))
        .accessibilityAddTraits(.isToggle)
    }
}
