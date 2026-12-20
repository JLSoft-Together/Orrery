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
                KitButton(title, variant: .secondary, size: .md) {
                    dismiss()
                    action()
                }
            }
            ToastCloseButton(action: dismiss)
                .kitID("toast", item.id.uuidString, part: "close")
        }
        .toastCardFrame()
        .accessibilityElement(children: .contain)
        .toneA11y(item.tone)
        .kitID("toast", item.id.uuidString)
        .onAppear { A11yAnnounce.post(A11yText.tone(item.tone), item.title, item.message) }
    }
}

struct ToastCloseButton: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let action: () -> Void

    var body: some View {
        let p = theme.palette
        Button(action: action) {
            KitIcon(.close, size: .md, tone: hovering ? .primary : .tertiary)
                .frame(width: Dim.Toast.close, height: Dim.Toast.close)
                .background(Circle().fill(hovering ? p.hover.color : Color.clear))
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .kitFocusable()
        .onHover { hovering = $0 }
        .help(L.s("banner.close"))
        .accessibilityLabel(L.s("banner.close"))
    }
}

struct ToastCardFrame: ViewModifier {
    func body(content: Content) -> some View {
        content
            .padding(.horizontal, Dim.Toast.padX)
            .padding(.vertical, Dim.Toast.padY)
            .frame(width: Dim.Toast.width)
            .elevation(.floating, surface: .raised, radius: Dim.Toast.radius)
    }
}

extension View {
    func toastCardFrame() -> some View { modifier(ToastCardFrame()) }
}
