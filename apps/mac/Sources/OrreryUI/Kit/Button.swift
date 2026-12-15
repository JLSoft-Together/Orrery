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
    let action: () -> Void

    public init(_ title: String, icon: Icon? = nil, variant: ButtonVariant = .secondary, shortcut: Shortcut? = nil, disabled: Bool = false, key: ButtonKey = .none, action: @escaping () -> Void) {
        self.key = key
        self.title = title
        self.icon = icon
        self.variant = variant
        self.shortcut = shortcut
        self.disabled = disabled
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            HStack(spacing: Space.sm) {
                if let icon { Image(systemName: icon.rawValue).font(.system(size: IconSize.sm.rawValue)) }
                Text(title).font(TypeStyle.smallStrong.font).lineLimit(1)
                if let shortcut { Text(shortcut.display).font(TypeStyle.monoSmall.font).opacity(0.7) }
            }
        }
        .buttonStyle(KitButtonStyle(variant: variant))
        .disabled(disabled)
        .modifier(ButtonKeyModifier(key: key))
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
    @Environment(ThemeStore.self) private var theme
    @Environment(\.isEnabled) private var enabled
    let variant: ButtonVariant

    public init(variant: ButtonVariant) {
        self.variant = variant
    }

    public func makeBody(configuration: Configuration) -> some View {
        let p = theme.palette
        let (fg, bg, border): (RGBA, RGBA, RGBA) = {
            switch variant {
            case .primary: (p.canvas, enabled ? p.ink : p.ink3, RGBA(0, alpha: 0))
            case .secondary: (p.ink, p.surface, p.line2)
            case .ghost: (p.ink2, configuration.isPressed ? p.selected : RGBA(0, alpha: 0), RGBA(0, alpha: 0))
            case .danger: (p.surface, p.error, RGBA(0, alpha: 0))
            }
        }()
        configuration.label
            .foregroundStyle(fg.color)
            .padding(.horizontal, Space.xl)
            .frame(height: Size.button)
            .background(bg.color, in: RoundedRectangle(cornerRadius: Radius.control))
            .overlay(RoundedRectangle(cornerRadius: Radius.control).strokeBorder(border.color))
            .overlay(RoundedRectangle(cornerRadius: Radius.control).fill(configuration.isPressed ? p.hover.color : .clear))
            .contentShape(RoundedRectangle(cornerRadius: Radius.control))
    }
}

public struct IconButton: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let icon: Icon
    let label: String
    let size: IconSize
    let action: () -> Void

    public init(_ icon: Icon, label: String, size: IconSize = .md, action: @escaping () -> Void) {
        self.icon = icon
        self.label = label
        self.size = size
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            KitIcon(icon, size: size, tone: hovering ? .primary : .tertiary)
                .frame(width: Size.control + 2, height: Size.control + 2)
                .background(RoundedRectangle(cornerRadius: Radius.tag).fill((hovering ? theme.palette.hover : RGBA(0, alpha: 0)).color))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hovering = $0 }
        .help(label)
        .accessibilityLabel(label)
    }
}
