import SwiftUI

public struct KitSecretField: View {
    @Environment(ThemeStore.self) private var theme
    @FocusState private var focused: Bool
    let placeholder: String
    @Binding var text: String
    let id: String
    let onSubmit: () -> Void

    public init(_ placeholder: String, text: Binding<String>, id: String, onSubmit: @escaping () -> Void = {}) {
        self.placeholder = placeholder
        self._text = text
        self.id = id
        self.onSubmit = onSubmit
    }

    public var body: some View {
        let p = theme.palette
        let shape = RoundedRectangle(cornerRadius: Dim.Field.radius, style: .continuous)
        SecureField("", text: $text, prompt: Text(verbatim: placeholder).foregroundStyle(p.ink3.color))
            .textFieldStyle(.plain)
            .font(Font(KitFieldSize.small.style.nsFont))
            .foregroundStyle(p.ink.color)
            .autocorrectionDisabled()
            .onSubmit(onSubmit)
            .focused($focused)
            .dialogRegister($focused)
            .padding(.horizontal, Dim.Field.padX - Space.xs)
            .frame(height: KitFieldSize.small.height)
            .frame(maxWidth: .infinity)
            .background(shape.fill((p.isDark ? p.ink.with(alpha: 0.04) : p.surface).color))
            .overlay(shape.strokeBorder(p.line2.color, lineWidth: Dim.Field.line))
            .accessibilityLabel(placeholder)
            .kitID("input", id)
    }
}
