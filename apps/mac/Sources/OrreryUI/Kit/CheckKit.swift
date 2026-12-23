import SwiftUI

public struct SizedDialog<Content: View, Footer: View>: View {
    @Environment(ThemeStore.self) private var theme
    let icon: Icon
    let title: String
    let size: CGSize
    let dismiss: () -> Void
    let content: Content
    let footer: Footer
    @State private var ring = DialogRing()

    public init(_ icon: Icon, title: String, size: CGSize, dismiss: @escaping () -> Void, @ViewBuilder content: () -> Content, @ViewBuilder footer: () -> Footer) {
        self.icon = icon
        self.title = title
        self.size = size
        self.dismiss = dismiss
        self.content = content()
        self.footer = footer()
    }

    public var body: some View {
        ZStack {
            theme.palette.scrim.onTapGesture(perform: dismiss)
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: Space.md) {
                    KitIcon(icon, size: .lg, tone: .secondary)
                    KitText(title, .title).frame(maxWidth: .infinity, alignment: .leading).accessibilityAddTraits(.isHeader)
                    KeyHint("esc")
                }
                .padding(.horizontal, Space.x3)
                .padding(.vertical, Space.xxl)
                .hairline(.bottom)
                content.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                HStack(spacing: Space.md) { footer }
                    .padding(.horizontal, Space.x3)
                    .padding(.vertical, Space.xl)
                    .hairline(.top)
            }
            .frame(width: size.width, height: size.height)
            .environment(\.dialogRing, ring)
            .background { DialogKeyAnchor(ring: ring, dismiss: dismiss) }
            .elevation(.floating, surface: .raised, radius: Radius.dialog)
            .accessibilityElement(children: .contain)
            .accessibilityAddTraits(.isModal)
        }
        .onExitCommand(perform: dismiss)
    }
}

public struct CheckRow: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let title: String
    let checked: Bool
    let partial: Bool
    let depth: Int
    let busy: Bool
    let action: () -> Void

    public init(_ title: String, checked: Bool, partial: Bool = false, depth: Int = 0, busy: Bool = false, action: @escaping () -> Void) {
        self.title = title
        self.checked = checked
        self.partial = partial
        self.depth = depth
        self.busy = busy
        self.action = action
    }

    public var body: some View {
        let p = theme.palette
        Button(action: action) {
            HStack(alignment: .top, spacing: Space.md) {
                KitIcon(partial ? .minus : (checked ? .checkOn : .checkOff), size: .lg, tone: checked || partial ? .accent : .tertiary)
                KitText(title, .body, tone: checked ? .tertiary : .primary, lines: 3)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(.leading, CGFloat(depth) * Space.treeIndent + Space.md)
            .padding(.trailing, Space.md)
            .padding(.vertical, Space.sm)
            .background(KitShape.control.fill((hovering && !busy ? p.hover : RGBA(0, alpha: 0)).color))
            .opacity(busy ? 0.55 : 1)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .dialogStop(!busy, outline: KitShape.control, press: action)
        .disabled(busy)
        .onHover { hovering = $0 }
        .accessibilityLabel(title)
        .accessibilityAddTraits(checked ? [.isButton, .isSelected] : .isButton)
    }
}
