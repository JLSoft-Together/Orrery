import SwiftUI

public struct ToastItem: Identifiable {
    public var id = UUID()
    public var icon: Icon
    public var title: String
    public var message: String?
    public var tone: Tone
    public var actionTitle: String?
    public var action: (() -> Void)?
    public var seconds: Double

    public init(_ icon: Icon, title: String, message: String? = nil, tone: Tone = .secondary, actionTitle: String? = nil, seconds: Double = 6, action: (() -> Void)? = nil) {
        self.icon = icon
        self.title = title
        self.message = message
        self.tone = tone
        self.actionTitle = actionTitle
        self.action = action
        self.seconds = seconds
    }
}

public struct ToastView: View {
    let item: ToastItem
    let dismiss: () -> Void

    public init(item: ToastItem, dismiss: @escaping () -> Void) {
        self.item = item
        self.dismiss = dismiss
    }

    public var body: some View {
        HStack(alignment: .center, spacing: Space.md) {
            KitIcon(item.icon, size: .lg, tone: item.tone)
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(item.title, .smallStrong, truncation: .middle)
                if let m = item.message { KitText(m, .small, tone: .secondary, lines: 2) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if let title = item.actionTitle, let action = item.action {
                KitButton(title, variant: .secondary) {
                    dismiss()
                    action()
                }
            }
            IconButton(.close, label: L.s("banner.close"), size: .sm, action: dismiss)
                .kitID("toast", item.id.uuidString, part: "close")
        }
        .padding(.horizontal, Space.xl)
        .padding(.vertical, Space.md)
        .frame(width: Size.toast)
        .elevation(.floating, surface: .raised)
        .accessibilityElement(children: .contain)
        .toneA11y(item.tone)
        .kitID("toast", item.id.uuidString)
        .onAppear { A11yAnnounce.post(A11yText.tone(item.tone), item.title, item.message) }
    }
}
