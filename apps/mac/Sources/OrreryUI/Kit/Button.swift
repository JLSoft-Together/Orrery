import SwiftUI

public enum ButtonVariant: Sendable {
    case primary, secondary, ghost, danger
}

public enum ButtonKey: Sendable {
    case none, confirm, cancel
}

public struct KitButton: View {
    let title: String
    let icon: Icon?
    let variant: ButtonVariant
    let shortcut: Shortcut?
    let disabled: Bool
    let key: ButtonKey
    let id: String?
    let feedback: FeedbackPhase
    let size: KitButtonSize
    let action: () -> Void

    public init(_ title: String, icon: Icon? = nil, variant: ButtonVariant = .secondary, size: KitButtonSize = .sm, shortcut: Shortcut? = nil, disabled: Bool = false, key: ButtonKey = .none, id: String? = nil, feedback: FeedbackPhase = .none, action: @escaping () -> Void) {
        self.size = size
        self.feedback = feedback
        self.key = key
        self.id = id
        self.title = title
        self.icon = icon
        self.variant = variant
        self.shortcut = shortcut
        self.disabled = disabled
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            HStack(spacing: size.gap) {
                if let icon { Image(systemName: icon.rawValue).font(.system(size: size.icon * 0.75)) }
                Text(title).font(size.style.font).lineLimit(1)
                if let shortcut { Text(shortcut.display).font(TypeStyle.monoSmall.font).opacity(0.7) }
            }
            .opacity(feedback.hasIndicator ? 0 : 1)
            .overlay { if feedback.hasIndicator { Spinner("button", size: .sm, tone: .secondary) } }
        }
        .buttonStyle(KitButtonStyle(variant: variant, size: size))
        .focusEffectDisabled()
        .kitFocusable(!(disabled || feedback.disablesInput), press: action)
        .disabled(disabled || feedback.disablesInput)
        .typeTracked()
        .modifier(ButtonKeyModifier(key: key))
        .kitID("button", id)
    }
}

struct ButtonKeyModifier: ViewModifier {
    let key: ButtonKey

    func body(content: Content) -> some View {
        switch key {
        case .none: content
        case .confirm: content.keyboardShortcut(.defaultAction)
        case .cancel: content.keyboardShortcut(.cancelAction)
        }
    }
}

public struct KitButtonStyle: ButtonStyle {
    let variant: ButtonVariant
    let size: KitButtonSize

    public init(variant: ButtonVariant, size: KitButtonSize = .sm) {
        self.variant = variant
        self.size = size
    }

    public func makeBody(configuration: Configuration) -> some View {
        ControlFace(variant: variant, size: size, pressed: configuration.isPressed) { configuration.label }
    }
}

public struct ControlFace<Label: View>: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isEnabled) private var enabled
    @Environment(\.isFocused) private var focused
    @State private var hovering = false
    let variant: ButtonVariant
    let size: KitButtonSize
    let pressed: Bool
    let hovered: Bool
    let ring: Bool
    let label: Label

    public init(variant: ButtonVariant, size: KitButtonSize = .sm, pressed: Bool = false, hovered: Bool = false, ring: Bool = false, @ViewBuilder label: () -> Label) {
        self.variant = variant
        self.size = size
        self.pressed = pressed
        self.hovered = hovered
        self.ring = ring
        self.label = label()
    }

    public var body: some View {
        let colors = ControlColors.of(variant, palette: theme.palette, enabled: enabled, pressed: pressed, hovering: hovering || hovered)
        label
            .foregroundStyle(colors.fg.color)
            .padding(.horizontal, size.padX())
            .frame(height: size.height)
            .shapeChrome(KitShape.control, fill: colors.bg, stroke: colors.border, focused: focused || ring)
            .onHover { hovering = $0 }
    }
}

public struct ControlColors: Equatable {
    public var fg: RGBA
    public var bg: RGBA
    public var border: RGBA

    public static func of(_ variant: ButtonVariant, palette p: Palette, enabled: Bool, pressed: Bool, hovering: Bool) -> ControlColors {
        let clear = RGBA(0, alpha: 0)
        let active = enabled && (pressed || hovering)
        switch variant {
        case .primary:
            let bg = enabled ? p.ink : p.ink3
            return ControlColors(fg: p.canvas, bg: active ? p.hover.over(bg) : bg, border: clear)
        case .secondary:
            return ControlColors(fg: enabled ? p.ink : p.ink3, bg: active ? p.hover.over(p.surface) : p.surface, border: p.line2)
        case .ghost:
            return ControlColors(fg: enabled ? p.ink2 : p.ink3, bg: pressed ? p.selected : hovering && enabled ? p.hover : clear, border: clear)
        case .danger:
            return ControlColors(fg: p.surface, bg: active ? p.hover.over(p.error) : p.error, border: clear)
        }
    }
}

public struct IconButton: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isFocused) private var focused
    @State private var hovering = false
    let icon: Icon
    let label: String
    let size: IconSize
    let id: String?
    let action: () -> Void

    public init(_ icon: Icon, label: String, size: IconSize = .md, id: String? = nil, action: @escaping () -> Void) {
        self.icon = icon
        self.label = label
        self.size = size
        self.id = id
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            KitIcon(icon, size: size, tone: hovering ? .primary : .tertiary)
                .frame(width: Size.control + 2, height: Size.control + 2)
                .shapeChrome(KitShape.tag, fill: hovering ? theme.palette.hover : RGBA(0, alpha: 0), focused: focused)
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable(outline: KitShape.tag, press: action)
        .onHover { hovering = $0 }
        .help(label)
        .accessibilityLabel(label)
        .kitID("button", id)
    }
}
