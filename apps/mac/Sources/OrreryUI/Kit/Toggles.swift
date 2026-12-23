import SwiftUI

public struct KitCheckbox: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isEnabled) private var enabled
    @State private var hovering = false
    let label: String
    let id: String
    let showsLabel: Bool
    @Binding var state: CheckState

    public init(_ label: String, id: String, showsLabel: Bool = true, state: Binding<CheckState>) {
        self.label = label
        self.id = id
        self.showsLabel = showsLabel
        self._state = state
    }

    public init(_ label: String, id: String, showsLabel: Bool = true, isOn: Binding<Bool>) {
        self.init(label, id: id, showsLabel: showsLabel, state:Binding(get: { isOn.wrappedValue ? .on : .off }, set: { isOn.wrappedValue = $0 == .on }))
    }

    private func toggle() {
        var m = ToggleModel(.checkbox, state, disabled: !enabled)
        if m.toggle() { state = m.state }
    }

    public var body: some View {
        let p = theme.palette
        let filled = state != .off
        Button(action: toggle) {
            HStack(spacing: Space.md) {
                ZStack {
                    CheckBoxShape.shape.fill(filled ? p.accent.color : (hovering ? p.hover.color : Color.clear))
                    CheckBoxShape.shape.strokeBorder((filled ? p.accent : p.line2).color, lineWidth: 1.5)
                    if state != .off {
                        KitIcon(state == .mixed ? .minus : .check, size: .sm, tone: .inverse, weight: .bold)
                    }
                }
                .frame(width: Dim.Toggle.check, height: Dim.Toggle.check)
                if showsLabel { KitText(label, .body, tone: enabled ? .primary : .tertiary) }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .dialogStop(enabled, outline: KitShape.tag, press: toggle)
        .onHover { hovering = $0 }
        .kitID("checkbox", id)
        .accessibilityLabel(label)
        .accessibilityValue(Self.value(state))
        .accessibilityAddTraits(.isToggle)
    }

    static func value(_ s: CheckState) -> String {
        switch s {
        case .off: L.s("control.off")
        case .on: L.s("control.on")
        case .mixed: L.s("control.mixed")
        }
    }
}

public struct KitRadioGroup<Value: Hashable>: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isEnabled) private var enabled
    let id: String
    let label: String
    let options: [(Value, String)]
    @Binding var selection: Value

    public init(_ label: String, id: String, options: [(Value, String)], selection: Binding<Value>) {
        self.label = label
        self.id = id
        self.options = options
        self._selection = selection
    }

    private func choose(_ value: Value) {
        var m = ToggleModel(.radio, .off, disabled: !enabled)
        if m.toggle() { selection = value }
    }

    public var body: some View {
        let p = theme.palette
        VStack(alignment: .leading, spacing: Space.sm) {
            ForEach(options, id: \.0) { value, title in
                let on = selection == value
                Button { choose(value) } label: {
                    HStack(spacing: Space.md) {
                        RadioMark(on: on, ring: on ? p.accent : p.line2, dot: p.accent)
                        KitText(title, .body, tone: enabled ? .primary : .tertiary)
                    }
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
                .dialogStop(enabled, outline: KitShape.tag) { choose(value) }
                .kitID("radio", id, part: String(describing: value))
                .accessibilityLabel(title)
                .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .accessibilityAddTraits(.isTabBar)
        .kitID("radiogroup", id)
    }
}

public struct KitSlider: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isEnabled) private var enabled
    @FocusState private var focused: Bool
    let label: String
    let id: String
    let range: ClosedRange<Double>
    let step: Double
    let format: (Double) -> String
    @Binding var value: Double

    public init(_ label: String, id: String, value: Binding<Double>, range: ClosedRange<Double>, step: Double = 1, format: @escaping (Double) -> String = { String(Int($0.rounded())) }) {
        self.label = label
        self.id = id
        self._value = value
        self.range = range
        self.step = step
        self.format = format
    }

    private var model: SliderModel {
        SliderModel(min: range.lowerBound, max: range.upperBound, step: step, value: value, disabled: !enabled)
    }

    private func apply(_ key: SliderKey, shift: Bool) -> KeyPress.Result {
        var m = model
        if m.key(key, shift: shift) { value = m.value }
        return .handled
    }

    public var body: some View {
        let p = theme.palette
        let m = model
        GeometryReader { geo in
            let w = geo.size.width
            let x = (w - Dim.Toggle.sliderKnob) * m.fraction
            ZStack(alignment: .leading) {
                Capsule().fill(p.line2.color).frame(height: Size.meterHeight)
                Capsule().fill(p.accent.color).frame(width: x + Dim.Toggle.sliderKnob / 2, height: Size.meterHeight)
                Circle()
                    .fill(p.raised.color)
                    .overlay(Circle().strokeBorder((focused ? p.accent : p.line2).color, lineWidth: focused ? Size.focusRing : 1))
                    .frame(width: Dim.Toggle.sliderKnob, height: Dim.Toggle.sliderKnob)
                    .offset(x: x)
            }
            .frame(height: Size.button)
            .contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: 0).onChanged { g in
                guard enabled, w > Dim.Toggle.sliderKnob else { return }
                let f = Double(min(max((g.location.x - Dim.Toggle.sliderKnob / 2) / (w - Dim.Toggle.sliderKnob), 0), 1))
                var next = model
                if next.set(range.lowerBound + f * (range.upperBound - range.lowerBound)) { value = next.value }
            })
        }
        .frame(height: Size.button)
        .focusable(enabled)
        .focused($focused)
        .focusEffectDisabled()
        .dialogRegister($focused, on: enabled)
        .onKeyPress(.leftArrow, phases: [.down, .repeat]) { apply(.left, shift: $0.modifiers.contains(.shift)) }
        .onKeyPress(.rightArrow, phases: [.down, .repeat]) { apply(.right, shift: $0.modifiers.contains(.shift)) }
        .onKeyPress(.downArrow, phases: [.down, .repeat]) { apply(.down, shift: $0.modifiers.contains(.shift)) }
        .onKeyPress(.upArrow, phases: [.down, .repeat]) { apply(.up, shift: $0.modifiers.contains(.shift)) }
        .onKeyPress(.home) { apply(.home, shift: false) }
        .onKeyPress(.end) { apply(.end, shift: false) }
        .kitID("slider", id)
        .accessibilityElement()
        .accessibilityLabel(label)
        .accessibilityValue(format(m.value))
        .accessibilityAdjustableAction { dir in
            var next = model
            if next.key(dir == .increment ? .right : .left) { value = next.value }
        }
    }
}
