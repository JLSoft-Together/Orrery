import SwiftUI

public struct KitTextField: View {
    @Environment(ThemeStore.self) private var theme
    let placeholder: String
    @Binding var text: String
    let icon: Icon?
    let onSubmit: () -> Void
    @FocusState private var focused: Bool
    let autoFocus: Bool

    public init(_ placeholder: String, text: Binding<String>, icon: Icon? = nil, autoFocus: Bool = false, onSubmit: @escaping () -> Void = {}) {
        self.placeholder = placeholder
        self._text = text
        self.icon = icon
        self.autoFocus = autoFocus
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let p = theme.palette
        HStack(spacing: Space.md) {
            if let icon { KitIcon(icon, size: .md, tone: .tertiary) }
            TextField(placeholder, text: $text)
                .textFieldStyle(.plain)
                .font(TypeStyle.body.font)
                .foregroundStyle(p.ink.color)
                .focused($focused)
                .onSubmit(onSubmit)
            if !text.isEmpty {
                IconButton(.close, label: L.s("field.clear"), size: .xs) { text = "" }
            }
        }
        .onAppear { if autoFocus { focused = true } }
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
    }
}

