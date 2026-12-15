import SwiftUI

public struct ConfirmCard: View {
    let icon: Icon
    let title: String
    let message: String
    let preview: [String]
    let confirmTitle: String
    let destructive: Bool
    let confirm: () -> Void
    let cancel: () -> Void

    public init(
        _ icon: Icon, title: String, message: String, preview: [String] = [], confirmTitle: String, destructive: Bool = true,
        confirm: @escaping () -> Void, cancel: @escaping () -> Void
    ) {
        self.icon = icon
        self.title = title
        self.message = message
        self.preview = preview
        self.confirmTitle = confirmTitle
        self.destructive = destructive
        self.confirm = confirm
        self.cancel = cancel
    }

    public var body: some View {
        DialogCard(icon, title: title, dismiss: cancel) {
            KitText(message, .body, tone: .secondary, lines: 4)
            if !preview.isEmpty { CodeBlock(preview.joined(separator: "\n")) }
        } footer: {
            Spacer(minLength: 0)
            KitButton(L.s("action.cancel"), key: .cancel, action: cancel)
            KitButton(confirmTitle, variant: destructive ? .danger : .primary, key: .confirm, action: confirm)
        }
        .accessibilityAddTraits(.isModal)
    }
}

public struct InlineNote: View {
    let text: String
    let tone: Tone
    let icon: Icon
    let close: (() -> Void)?

    public init(_ text: String, tone: Tone = .secondary, icon: Icon = .info, close: (() -> Void)? = nil) {
        self.text = text
        self.tone = tone
        self.icon = icon
        self.close = close
    }

    public var body: some View {
        HStack(alignment: .top, spacing: Space.sm) {
            KitIcon(icon, size: .sm, tone: tone)
            KitText(text, .small, tone: tone, lines: 3).frame(maxWidth: .infinity, alignment: .leading)
            if let close { IconButton(.close, label: L.s("action.close"), size: .xs, action: close) }
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.sm)
        .accessibilityElement(children: .combine)
    }
}

public struct KitTextArea: View {
    @Environment(ThemeStore.self) private var theme
    let placeholder: String
    @Binding var text: String
    let disabled: Bool
    let submit: () -> Void

    public init(_ placeholder: String, text: Binding<String>, disabled: Bool = false, submit: @escaping () -> Void) {
        self.placeholder = placeholder
        self._text = text
        self.disabled = disabled
        self.submit = submit
    }

    public var body: some View {
        let p = theme.palette
        ZStack(alignment: .topLeading) {
            if text.isEmpty {
                KitText(placeholder, .body, tone: .tertiary, lines: 2)
                    .padding(.horizontal, Space.md)
                    .padding(.vertical, Space.sm)
                    .allowsHitTesting(false)
            }
            TextEditor(text: $text)
                .font(TypeStyle.body.font)
                .foregroundStyle(p.ink.color)
                .scrollContentBackground(.hidden)
                .padding(.horizontal, Space.xs)
                .padding(.vertical, Space.xs)
                .disabled(disabled)
                .accessibilityLabel(placeholder)
            KeyAction(Shortcut("↩", .command), action: submit)
        }
        .frame(minHeight: Size.textArea, maxHeight: Size.textArea * 2)
        .elevation(.hairline, surface: .sunken, radius: Radius.control)
    }
}
