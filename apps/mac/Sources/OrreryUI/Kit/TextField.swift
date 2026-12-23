import SwiftUI

public enum KitFieldAppearance: Sendable {
    case bordered, bare
}

public struct KitTextField: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.dialogRing) private var ring
    let placeholder: String
    @Binding var text: String
    let icon: Icon?
    let autoFocus: Bool
    let id: String?
    let size: KitFieldSize
    let appearance: KitFieldAppearance
    let onKey: (FieldKey) -> Bool

    public init(_ placeholder: String, text: Binding<String>, icon: Icon? = nil, autoFocus: Bool = false, id: String? = nil, size: KitFieldSize = .small, appearance: KitFieldAppearance = .bordered, onSubmit: @escaping () -> Void = {}) {
        self.init(placeholder, text: text, icon: icon, autoFocus: autoFocus, id: id, size: size, appearance: appearance) { key in
            guard key == .submit else { return false }
            onSubmit()
            return true
        }
    }

    public init(_ placeholder: String, text: Binding<String>, icon: Icon? = nil, autoFocus: Bool = false, id: String? = nil, size: KitFieldSize = .small, appearance: KitFieldAppearance = .bordered, onKey: @escaping (FieldKey) -> Bool) {
        self.id = id
        self.size = size
        self.appearance = appearance
        self.placeholder = placeholder
        self._text = text
        self.icon = icon
        self.autoFocus = autoFocus
        self.onKey = onKey
    }

    public var body: some View {
        let p = theme.palette
        let row = HStack(spacing: Space.md) {
            if let icon { KitIcon(icon, size: .md, tone: .tertiary) }
            KeyField(placeholder: placeholder, text: $text, palette: p, autoFocus: autoFocus, onKey: onKey, style: size.style, fieldID: id, ring: ring)
                .frame(maxWidth: .infinity)
            if !text.isEmpty {
                IconButton(.close, label: L.s("field.clear"), size: .xs) { text = "" }
            }
        }
        Group {
            if appearance == .bordered {
                row
                    .padding(.horizontal, Dim.Field.padX - Space.xs)
                    .frame(height: size.height)
                    .background(RoundedRectangle(cornerRadius: Dim.Field.radius, style: .continuous).fill((p.isDark ? p.ink.with(alpha: 0.04) : p.surface).color))
                    .overlay(RoundedRectangle(cornerRadius: Dim.Field.radius, style: .continuous).strokeBorder(p.line2.color, lineWidth: Dim.Field.line))
            } else {
                row
            }
        }
        .kitID("input", id)
    }
}

public struct PromptBox<Tools: View>: View {
    let placeholder: String
    let tools: Tools

    public init(placeholder: String, @ViewBuilder tools: () -> Tools) {
        self.placeholder = placeholder
        self.tools = tools()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Dim.Composer.gap) {
            KitText(placeholder, .bodyLarge, tone: .tertiary, lines: 2)
                .padding(.horizontal, Dim.Composer.fieldPadX)
                .padding(.top, Dim.Composer.fieldPadY)
                .frame(maxWidth: .infinity, minHeight: Dim.Composer.fieldMin, alignment: .topLeading)
            HStack(spacing: Dim.ChatSend.chipGap) { tools }
        }
        .padding(Dim.Composer.pad)
        .elevation(.raised, surface: .raised, radius: Dim.Composer.radius)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(placeholder)
    }
}


public struct ComposerSendButton: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let label: String
    let enabled: Bool
    let action: () -> Void

    public init(label: String, enabled: Bool, action: @escaping () -> Void) {
        self.label = label
        self.enabled = enabled
        self.action = action
    }

    public var body: some View {
        let p = theme.palette
        Button(action: action) {
            KitIcon(.send, size: .lg, tone: enabled ? .inverse : .tertiary)
                .frame(width: Dim.ChatSend.button, height: Dim.ChatSend.button)
                .background(Circle().fill((enabled ? p.accent : p.ink.with(alpha: hovering ? Dim.Tint.selected(dark: p.isDark) : Dim.Tint.hover(dark: p.isDark))).color))
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable()
        .disabled(!enabled)
        .onHover { hovering = $0 }
        .help(label)
        .accessibilityLabel(label)
        .kitID("button", "composer-send")
    }
}
