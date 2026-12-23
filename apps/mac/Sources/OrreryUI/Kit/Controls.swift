import SwiftUI

public struct KeyAction: View {
    let shortcut: Shortcut
    let action: () -> Void

    public init(_ shortcut: Shortcut, action: @escaping () -> Void) {
        self.shortcut = shortcut
        self.action = action
    }

    public var body: some View {
        Button(action: action) { EmptyView() }
            .buttonStyle(.plain)
            .keyboardShortcut(shortcut.keyEquivalent, modifiers: shortcut.mods.swiftUI)
            .frame(width: 0, height: 0)
            .opacity(0)
            .accessibilityHidden(true)
    }
}

extension Shortcut {
    public var keyEquivalent: KeyEquivalent {
        switch key {
        case "↩": .return
        case "esc": .escape
        default: KeyEquivalent(Character(key))
        }
    }
}

extension Mods {
    public var swiftUI: EventModifiers {
        var m: EventModifiers = []
        if contains(.command) { m.insert(.command) }
        if contains(.control) { m.insert(.control) }
        if contains(.option) { m.insert(.option) }
        if contains(.shift) { m.insert(.shift) }
        return m
    }
}

public struct KitToggle: View {
    @Environment(ThemeStore.self) private var theme
    let label: String
    let id: String?
    let showsLabel: Bool
    @Binding var isOn: Bool

    public init(_ label: String, id: String? = nil, showsLabel: Bool = false, isOn: Binding<Bool>) {
        self.label = label
        self.id = id
        self.showsLabel = showsLabel
        self._isOn = isOn
    }

    public var body: some View {
        if showsLabel {
            HStack(spacing: Space.sm) {
                toggle
                KitText(label, .small, tone: .secondary).accessibilityHidden(true)
            }
        } else {
            toggle
        }
    }

    private var toggle: some View {
        Toggle(label, isOn: $isOn)
            .toggleStyle(.switch)
            .labelsHidden()
            .controlSize(.small)
            .tint(theme.palette.accent.color)
            .focusEffectDisabled()
            .dialogStop(outline: Capsule()) { isOn.toggle() }
            .accessibilityLabel(label)
            .kitID("switch", id)
    }
}

public struct KitStepper: View {
    let label: String
    let value: Int
    let range: ClosedRange<Int>
    let format: (Int) -> String
    let change: (Int) -> Void

    public init(_ label: String, value: Int, range: ClosedRange<Int>, format: @escaping (Int) -> String = { "\($0)" }, change: @escaping (Int) -> Void) {
        self.label = label
        self.value = value
        self.range = range
        self.format = format
        self.change = change
    }

    public var body: some View {
        HStack(spacing: Space.xs) {
            IconButton(.minus, label: L.s("control.decrease")) { change(max(range.lowerBound, value - 1)) }
                .disabled(value <= range.lowerBound)
            KitText(format(value), .mono)
                .frame(minWidth: Size.button)
                .accessibilityLabel(label)
                .accessibilityValue(format(value))
            IconButton(.plus, label: L.s("control.increase")) { change(min(range.upperBound, value + 1)) }
                .disabled(value >= range.upperBound)
        }
    }
}

public struct SettingsRow<Control: View>: View {
    let title: String
    let detail: String?
    let control: Control
    let stacks: Bool
    @Environment(\.density) private var density

    public init(_ title: String, detail: String? = nil, stacks: Bool = false, @ViewBuilder control: () -> Control) {
        self.title = title
        self.detail = detail
        self.stacks = stacks
        self.control = control()
    }

    public var body: some View {
        Group {
            if stacks {
                ViewThatFits(in: .horizontal) {
                    inline
                    VStack(alignment: .leading, spacing: Space.sm) {
                        label
                        control
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
            } else {
                inline
            }
        }
        .padding(.vertical, density.settingsPadY)
        .frame(minHeight: density.settingsRowMin)
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
    }

    private var inline: some View {
        HStack(alignment: .center, spacing: Space.xl) {
            label.frame(minWidth: Size.settingsLabel, idealWidth: Size.settingsLabel, maxWidth: .infinity, alignment: .leading)
            control
        }
    }

    private var label: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            KitText(title, .body)
            if let detail { KitText(detail, .small, tone: .tertiary, lines: 2) }
        }
    }
}

public struct TitleHint: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let shortcut: Shortcut
    let label: String
    let action: () -> Void

    public init(_ shortcut: Shortcut, label: String, action: @escaping () -> Void) {
        self.shortcut = shortcut
        self.label = label
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            HStack(spacing: Space.xs) {
                KeyHint(shortcut)
                KitText(label, .small, tone: hovering ? .primary : .secondary)
            }
            .padding(.horizontal, Space.sm)
            .frame(height: Size.toolbarHint)
            .shapeChrome(KitShape.control, fill: hovering ? theme.palette.hover : RGBA(0, alpha: 0))
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable(press: action)
        .onHover { hovering = $0 }
        .fixedSize()
        .help(label)
        .accessibilityLabel(label)
    }
}

public struct FindBar: View {
    let placeholder: String
    @Binding var query: String
    let status: String?
    let onKey: (FieldKey) -> Bool
    let previous: () -> Void
    let next: () -> Void

    public init(_ placeholder: String, query: Binding<String>, status: String?, onKey: @escaping (FieldKey) -> Bool, previous: @escaping () -> Void, next: @escaping () -> Void) {
        self.placeholder = placeholder
        self._query = query
        self.status = status
        self.onKey = onKey
        self.previous = previous
        self.next = next
    }

    public var body: some View {
        HStack(spacing: Space.xs) {
            KitTextField(placeholder, text: $query, icon: .search, appearance: .bare, onKey: onKey)
                .frame(width: Size.findField)
            if let status { KitText(status, .small, tone: .tertiary).monospacedDigit().fixedSize() }
            IconButton(.chevronUp, label: L.s("find.previous"), action: previous)
            IconButton(.chevronDown, label: L.s("find.next"), action: next)
        }
        .padding(.horizontal, Space.sm)
        .frame(height: Size.button)
        .elevation(.hairline, surface: .sunken, radius: Radius.control)
    }
}
