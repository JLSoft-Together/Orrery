import SwiftUI

public struct SideSheet<Content: View>: View {
    @Environment(ThemeStore.self) private var theme
    let id: String
    let title: String
    let width: CGFloat
    let busy: Bool
    let close: () -> Void
    let content: Content

    public init(id: String, title: String, width: CGFloat = Size.sideSheet, busy: Bool = false, close: @escaping () -> Void, @ViewBuilder content: () -> Content) {
        self.id = id
        self.title = title
        self.width = width
        self.busy = busy
        self.close = close
        self.content = content()
    }

    public var body: some View {
        let p = theme.palette
        ZStack(alignment: .trailing) {
            p.scrim.onTapGesture { if !busy { close() } }
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: Space.md) {
                    KitText(title, .title).frame(maxWidth: .infinity, alignment: .leading).accessibilityAddTraits(.isHeader)
                    IconButton(.close, label: L.s("action.close"), size: .xs, action: close)
                        .disabled(busy)
                        .kitID("sheet.close", id)
                }
                .padding(.horizontal, Space.x3)
                .frame(height: Size.pageHead)
                .hairline(.bottom)
                content.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                if !busy { KeyAction(Shortcut("esc", []), action: close) }
            }
            .frame(width: width)
            .frame(maxHeight: .infinity)
            .background(p.raised.color)
            .overlay(alignment: .leading) { Rectangle().fill(p.line2.color).frame(width: Size.seam) }
            .shadow(color: p.shadowFloating, radius: 18, x: -4)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(title)
            .accessibilityAddTraits(.isModal)
            .kitID("sheet", id)
        }
    }
}
