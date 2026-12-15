import SwiftUI

public struct Tab<Leading: View>: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let title: String
    let active: Bool
    let groupFocused: Bool
    let onTap: () -> Void
    let onClose: () -> Void
    let leading: Leading

    public init(_ title: String, active: Bool, groupFocused: Bool, onTap: @escaping () -> Void, onClose: @escaping () -> Void, @ViewBuilder leading: () -> Leading) {
        self.title = title
        self.active = active
        self.groupFocused = groupFocused
        self.onTap = onTap
        self.onClose = onClose
        self.leading = leading()
    }

    public var body: some View {
        let p = theme.palette
        let strong = active && groupFocused
        let fill: RGBA = active ? (strong ? p.raised : p.hover) : (hovering ? p.hover : RGBA(0, alpha: 0))
        HStack(spacing: Space.sm) {
            leading
            KitText(title, .small, tone: active ? .primary : .secondary)
            IconButton(.close, label: L.s("ws.closeTab"), size: .xs, action: onClose)
                .frame(width: Size.tag, height: Size.tag)
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.tab)
        .frame(maxWidth: Size.tabMax)
        .shapeChrome(Capsule(), fill: fill, stroke: active ? p.line2 : RGBA(0, alpha: 0))
        .shadow(color: strong ? p.shadowSmall : .clear, radius: 1, y: 1)
        .onTapGesture(perform: onTap)
        .onHover { hovering = $0 }
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(active ? [.isButton, .isSelected] : .isButton)
    }
}

public struct TabStrip<Tabs: View, Trailing: View>: View {
    let tabs: Tabs
    let trailing: Trailing

    public init(@ViewBuilder tabs: () -> Tabs, @ViewBuilder trailing: () -> Trailing) {
        self.tabs = tabs()
        self.trailing = trailing()
    }

    public var body: some View {
        HStack(spacing: Space.xs) {
            ScrollView(.horizontal) {
                HStack(spacing: Space.xs) { tabs }.padding(.horizontal, Space.xxs / 2)
            }
            .scrollIndicators(.never)
            Spacer(minLength: 0)
            trailing
        }
        .padding(.horizontal, Space.md)
        .frame(height: Size.tabStrip)
        .kitSurface(.chrome)
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
    }
}

public struct Segmented<Value: Hashable>: View {
    @Environment(ThemeStore.self) private var theme
    let options: [(Value, String)]
    @Binding var selection: Value

    public init(_ options: [(Value, String)], selection: Binding<Value>) {
        self.options = options
        self._selection = selection
    }

    public var body: some View {
        let p = theme.palette
        HStack(spacing: Space.xxs) {
            ForEach(options, id: \.0) { value, label in
                let on = selection == value
                Button { selection = value } label: {
                    KitText(label, .small, tone: on ? .primary : .tertiary)
                        .padding(.horizontal, Space.md)
                        .frame(height: Size.control - Space.xxs * 2)
                        .shapeChrome(KitShape.inner, fill: on ? p.selected : RGBA(0, alpha: 0))
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
                .accessibilityAddTraits(on ? .isSelected : [])
            }
        }
        .padding(Space.xxs)
        .shapeChrome(KitShape.control, fill: RGBA(0, alpha: 0), stroke: p.line2)
        .fixedSize()
    }
}
