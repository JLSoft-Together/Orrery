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
        DialogCard(icon, title: title, dismiss: cancel, size: preview.isEmpty ? .sm : .md) {
            KitText(message, .body, tone: .secondary, lines: 12)
            if !preview.isEmpty { CodeBlock(preview.joined(separator: "\n")) }
        } footer: {
            Spacer(minLength: 0)
            KitButton(L.s("action.cancel"), size: .md, key: .cancel, action: cancel)
            KitButton(confirmTitle, variant: destructive ? .danger : .primary, size: .md, key: .confirm, action: confirm)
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
        .accessibilityElement(children: .contain)
        .toneA11y(tone)
    }
}
