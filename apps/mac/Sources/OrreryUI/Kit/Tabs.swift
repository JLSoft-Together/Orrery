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
    @FocusState private var focused: Bool
    let options: [(Value, String)]
    let disabled: Set<Value>
    let role: SegRole
    let label: String?
    let id: String?
    @Binding var selection: Value

    public init(_ options: [(Value, String)], selection: Binding<Value>, disabled: Set<Value> = [], role: SegRole = .radiogroup, label: String? = nil, id: String? = nil) {
        self.options = options
        self.disabled = disabled
        self.role = role
        self.label = label
        self.id = id
        self._selection = selection
    }

    private func nav(_ key: NavKey) -> KeyPress.Result {
        var m = SegmentedModel(count: options.count, selected: options.firstIndex { $0.0 == selection } ?? 0, disabled: Set(options.indices.filter { disabled.contains(options[$0].0) }), role: role)
        if m.key(key) { selection = options[m.selected].0 }
        return .handled
    }

    public var body: some View {
        let p = theme.palette
        HStack(spacing: Space.xxs) {
            ForEach(options, id: \.0) { value, title in
                let on = selection == value
                let off = disabled.contains(value)
                Button { if !off { selection = value } } label: {
                    KitText(title, .small, tone: on ? .primary : .tertiary)
                        .padding(.horizontal, Space.md)
                        .frame(height: Size.control - Space.xxs * 2)
                        .shapeChrome(KitShape.inner, fill: on ? p.selected : RGBA(0, alpha: 0))
                        .opacity(off ? 0.45 : 1)
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
                .disabled(off)
                .accessibilityLabel(title)
                .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
                .modifier(OptionalKitID(kind: "segment", name: id, part: String(describing: value)))
            }
        }
        .padding(Space.xxs)
        .shapeChrome(KitShape.control, fill: RGBA(0, alpha: 0), stroke: p.line2, focused: focused)
        .fixedSize()
        .focusable()
        .focused($focused)
        .focusEffectDisabled()
        .onKeyPress(.leftArrow) { nav(.left) }
        .onKeyPress(.rightArrow) { nav(.right) }
        .onKeyPress(.home) { nav(.home) }
        .onKeyPress(.end) { nav(.end) }
        .accessibilityElement(children: .contain)
        .modifier(OptionalLabel(label: label))
        .accessibilityAddTraits(role == .tablist ? .isTabBar : [])
        .modifier(OptionalKitID(kind: "segmented", name: id, part: nil))
    }
}

struct OptionalLabel: ViewModifier {
    let label: String?

    func body(content: Content) -> some View {
        if let label { content.accessibilityLabel(label) } else { content }
    }
}

struct OptionalKitID: ViewModifier {
    let kind: String
    let name: String?
    let part: String?

    func body(content: Content) -> some View {
        if let name {
            if let part { content.kitID(kind, name, part: part) } else { content.kitID(kind, name) }
        } else {
            content
        }
    }
}
