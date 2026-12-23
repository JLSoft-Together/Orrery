import SwiftUI
import OrreryBridge

public enum TabDivider {
    public static func between(active: Int, count: Int, index: Int) -> Bool {
        index + 1 < count && index != active && index + 1 != active
    }
}

public struct Tab<Leading: View>: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.elevationChrome) private var chrome
    @State private var hovering = false
    @State private var flashSeq = 0
    @State private var flashLevel = 0.0
    @State private var flashStatus: SessionStatus = .done
    @State private var labelSeq = 0
    @State private var labelLevel = 0.0
    let fx: TabFx
    let title: String
    let active: Bool
    let groupFocused: Bool
    let dividerAfter: Bool
    let onTap: () -> Void
    let onClose: () -> Void
    let onMore: (() -> Void)?
    let onDoubleTap: (() -> Void)?
    let leading: Leading

    public init(_ title: String, active: Bool, groupFocused: Bool, dividerAfter: Bool = false, fx: TabFx = TabFx(), onTap: @escaping () -> Void, onClose: @escaping () -> Void, onMore: (() -> Void)? = nil, onDoubleTap: (() -> Void)? = nil, @ViewBuilder leading: () -> Leading) {
        self.fx = fx
        self.onMore = onMore
        self.onDoubleTap = onDoubleTap
        self.title = title
        self.active = active
        self.groupFocused = groupFocused
        self.dividerAfter = dividerAfter
        self.onTap = onTap
        self.onClose = onClose
        self.leading = leading()
    }

    public var body: some View {
        let p = theme.palette
        let shape = RoundedRectangle(cornerRadius: Dim.Tabs.radius, style: .continuous)
        let showsClose = active || hovering
        HStack(spacing: Space.sm) {
            leading
            KitText(title, .small, tone: active ? .primary : .secondary, truncation: .tail)
                .opacity(active && !groupFocused ? Dim.Tabs.unfocusedInk : 1)
                .background(RoundedRectangle(cornerRadius: Dim.Tabs.labelRadius, style: .continuous).fill(p.accent.with(alpha: Dim.Tabs.labelAlpha).color).opacity(labelLevel))
            Spacer(minLength: 0)
            if let onMore {
                IconButton(.more, label: L.s("ws.tabMenu"), size: .xs, action: onMore)
                    .frame(width: Dim.Tabs.close, height: Dim.Tabs.close)
                    .opacity(hovering ? 1 : 0)
                    .allowsHitTesting(hovering)
            }
            IconButton(.close, label: L.s("ws.closeTab"), size: .xs, action: onClose)
                .frame(width: Dim.Tabs.close, height: Dim.Tabs.close)
                .opacity(showsClose ? 1 : 0)
                .allowsHitTesting(showsClose)
        }
        .padding(.horizontal, Dim.Tabs.padX)
        .frame(height: Dim.Tabs.height)
        .frame(minWidth: Dim.Tabs.min, maxWidth: Dim.Tabs.max)
        .background(shape.fill(fill(p).color))
        .overlay { shape.fill(Tone.status(flashStatus).rgba(p).with(alpha: Dim.Tabs.flashAlpha).color).opacity(flashLevel).allowsHitTesting(false) }
        .overlay { if fx.dropTarget { shape.stroke(p.accent.color, lineWidth: Size.focusRing).allowsHitTesting(false) } }
        .scaleEffect(fx.dropTarget && theme.motion == .full ? Dim.Tabs.dropScale : 1)
        .animation(theme.motion == .full ? .spring(response: Dim.Tabs.springResponse, dampingFraction: Dim.Tabs.springDamping) : nil, value: fx.dropTarget)
        .contentShape(shape)
        .overlay(alignment: .trailing) { divider(p) }
        .onTapGesture(perform: onTap)
        .simultaneousGesture(TapGesture(count: 2).onEnded { onDoubleTap?() })
        .onHover { hovering = $0 }
        .onChange(of: fx.status) { old, new in
            guard TabFlash.shouldFlash(from: old, to: new), let new else { return }
            flashStatus = new
            snap { flashLevel = 1 }
            flashSeq += 1
        }
        .onChange(of: title) {
            guard theme.motion == .full else { return }
            snap { labelLevel = 1 }
            labelSeq += 1
        }
        .task(id: flashSeq) { await fade(seq: flashSeq) { flashLevel = 0 } }
        .task(id: labelSeq) { await fade(seq: labelSeq) { labelLevel = 0 } }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(title)
        .accessibilityValue(fx.status.map { L.s($0.labelKey) } ?? "")
        .accessibilityAddTraits(active ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { onTap() }
        .accessibilityAction(named: L.s("ws.closeTab")) { onClose() }
        .accessibilityAction(named: L.s("ws.tabMenu")) { onMore?() }
    }

    private func snap(_ change: () -> Void) {
        var t = Transaction()
        t.disablesAnimations = true
        withTransaction(t, change)
    }

    private func fade(seq: Int, _ change: @escaping () -> Void) async {
        guard seq > 0 else { return }
        if theme.motion != .full {
            try? await Task.sleep(for: .seconds(TabFlash.staticHoldSeconds))
            guard !Task.isCancelled else { return }
            snap(change)
            return
        }
        try? await Task.sleep(for: .milliseconds(40))
        guard !Task.isCancelled else { return }
        withAnimation(.easeOut(duration: Motion.seconds(theme.motion, .signal))) { change() }
    }

    private func fill(_ p: Palette) -> RGBA {
        if active { return groupFocused ? PaneColors(chrome).tabActive : p.ink.with(alpha: Dim.Tint.selected(dark: p.isDark)) }
        return hovering ? p.ink.with(alpha: Dim.Tint.tabHover(dark: p.isDark)) : RGBA(0, alpha: 0)
    }

    @ViewBuilder private func divider(_ p: Palette) -> some View {
        if dividerAfter && !hovering {
            Rectangle()
                .fill(p.line.color)
                .frame(width: Size.seam)
                .padding(.vertical, Dim.Tabs.dividerInset)
                .offset(x: Dim.Tabs.stripGap / 2 + Size.seam / 2)
                .allowsHitTesting(false)
                .accessibilityHidden(true)
        }
    }
}

public struct TabStrip<Tabs: View, Trailing: View>: View {
    let tabs: Tabs
    let trailing: Trailing
    let onWidth: ((CGFloat) -> Void)?

    public init(onWidth: ((CGFloat) -> Void)? = nil, @ViewBuilder tabs: () -> Tabs, @ViewBuilder trailing: () -> Trailing) {
        self.onWidth = onWidth
        self.tabs = tabs()
        self.trailing = trailing()
    }

    @State private var totalWidth: CGFloat = 0
    @State private var trailingWidth: CGFloat = 0

    public var body: some View {
        Color.clear
            .frame(maxWidth: .infinity)
            .frame(height: Dim.Tabs.stripHeight)
            .onGeometryChange(for: CGFloat.self) { $0.size.width } action: {
                totalWidth = $0
                report()
            }
            .overlay(alignment: .leading) {
                HStack(spacing: Dim.Tabs.stripGap) {
                    tabArea
                    trailing
                        .fixedSize()
                        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: {
                            trailingWidth = $0
                            report()
                        }
                }
                .padding(.horizontal, Dim.Tabs.stripPad)
            }
            .clipped()
            .kitSurface(.chrome)
            .hairline(.bottom)
            .accessibilityElement(children: .contain)
    }

    @ViewBuilder private var tabArea: some View {
        let row = HStack(spacing: Dim.Tabs.stripGap) { tabs }
        if totalWidth > 0 {
            row.frame(width: tabAreaWidth, alignment: .leading).clipped()
        } else {
            row.frame(maxWidth: .infinity, alignment: .leading).clipped()
        }
    }

    private var tabAreaWidth: CGFloat {
        max(totalWidth - Dim.Tabs.stripPad * 2 - trailingWidth - Dim.Tabs.stripGap, 0)
    }

    private func report() {
        guard totalWidth > 0 else { return }
        onWidth?(tabAreaWidth)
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
                .kitID("segmented", id, part: String(describing: value))
            }
        }
        .padding(Space.xxs)
        .shapeChrome(KitShape.control, fill: RGBA(0, alpha: 0), stroke: p.line2, focused: focused)
        .fixedSize()
        .focusable()
        .focused($focused)
        .focusEffectDisabled()
        .dialogRegister($focused)
        .onKeyPress(.leftArrow) { nav(.left) }
        .onKeyPress(.rightArrow) { nav(.right) }
        .onKeyPress(.home) { nav(.home) }
        .onKeyPress(.end) { nav(.end) }
        .accessibilityElement(children: .contain)
        .modifier(OptionalLabel(label: label))
        .accessibilityAddTraits(role == .tablist ? .isTabBar : [])
        .kitID("segmented", id)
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
