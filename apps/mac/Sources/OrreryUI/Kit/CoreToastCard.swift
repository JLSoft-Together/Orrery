import SwiftUI
import OrreryBridge

public enum CoreToastLook {
    public static func of(_ kind: CoreToastKind) -> (icon: Icon, status: SessionStatus) {
        switch kind {
        case .info: (.info, .idle)
        case .warning: (.waiting, .waiting)
        case .undo: (.undo, .idle)
        case .break: (.waiting, .idle)
        case .phoneFail: (.phone, .error)
        }
    }
}

public struct CoreToastCard: View {
    let toast: CoreToast
    let hold: (Bool) -> Void
    let act: (String) -> Void
    let close: () -> Void

    public init(toast: CoreToast, hold: @escaping (Bool) -> Void, act: @escaping (String) -> Void, close: @escaping () -> Void) {
        self.toast = toast
        self.hold = hold
        self.act = act
        self.close = close
    }

    public var body: some View {
        let look = CoreToastLook.of(toast.kind)
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(alignment: .top, spacing: Space.md) {
                KitIcon(look.icon, size: .lg, tone: .status(look.status))
                VStack(alignment: .leading, spacing: Space.xxs) {
                    if let title = toast.title { KitText(title, .smallStrong, truncation: .middle) }
                    KitText(toast.text, .small, lines: 3)
                    if let detail = toast.detail { KitText(detail, .small, tone: .secondary, lines: 2) }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                IconButton(.close, label: L.s("banner.close"), size: .sm, action: close)
            }
            if !toast.actions.isEmpty {
                HStack(spacing: Space.sm) {
                    Spacer(minLength: 0)
                    ForEach(toast.actions) { a in
                        KitButton(a.label, variant: a.primary ? .primary : .secondary) { act(a.id) }
                    }
                }
            }
        }
        .padding(.horizontal, Space.xl)
        .padding(.vertical, Space.md)
        .frame(width: Size.toast)
        .elevation(.floating, surface: .raised)
        .onHover(perform: hold)
        .accessibilityElement(children: .contain)
        .toneA11y(.status(look.status))
        .onAppear { A11yAnnounce.post(A11yText.tone(.status(look.status)), toast.title, toast.text) }
    }
}
