import SwiftUI

public enum KitFieldAppearance: Sendable {
    case bordered, bare
}

public struct KitTextField: View {
    @Environment(ThemeStore.self) private var theme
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
            KeyField(placeholder: placeholder, text: $text, palette: p, autoFocus: autoFocus, onKey: onKey, style: size.style)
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
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(placeholder, .body, tone: .tertiary, lines: 2)
                .frame(maxWidth: .infinity, minHeight: Size.promptMin, alignment: .topLeading)
            HStack(spacing: Space.sm) { tools }
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.md)
        .elevation(.raised, surface: .raised)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(placeholder)
    }
}

