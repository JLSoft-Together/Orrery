import SwiftUI
import OrreryBridge

public enum SplitPane: Sendable, Hashable {
    case left, right
}

public struct SplitDiffView<Popup: View>: View {
    @Environment(ThemeStore.self) private var theme
    let split: DiffSplit
    let current: Int?
    let canRevert: Bool
    let revertBlocked: String?
    let sides: (left: String, right: String)
    let onExpand: (String) -> Void
    let onRevert: (Int) -> Void
    let onFocus: (Int) -> Void
    let isSelected: (SplitRow, SplitPane) -> Bool
    let onSelect: ((SplitRow, SplitPane, Bool) -> Void)?
    @Binding var popup: Int?
    let popupContent: (Int) -> Popup

    public init(
        _ split: DiffSplit, current: Int? = nil, canRevert: Bool = false, revertBlocked: String? = nil, sides: (left: String, right: String),
        popup: Binding<Int?>, onExpand: @escaping (String) -> Void = { _ in }, onRevert: @escaping (Int) -> Void = { _ in },
        onFocus: @escaping (Int) -> Void = { _ in }, isSelected: @escaping (SplitRow, SplitPane) -> Bool = { _, _ in false },
        onSelect: ((SplitRow, SplitPane, Bool) -> Void)? = nil, @ViewBuilder popupContent: @escaping (Int) -> Popup
    ) {
        self.split = split
        self.current = current
        self.canRevert = canRevert
        self.revertBlocked = revertBlocked
        self.sides = sides
        self._popup = popup
        self.onExpand = onExpand
        self.onRevert = onRevert
        self.onFocus = onFocus
        self.isSelected = isSelected
        self.onSelect = onSelect
        self.popupContent = popupContent
    }

    @State private var leftPos = ScrollPosition(edge: .top)
    @State private var rightPos = ScrollPosition(edge: .top)
    @State private var leftY: CGFloat = 0
    @State private var rightY: CGFloat = 0
    @State private var viewport: CGFloat = 0
    @State private var leftWidth: CGFloat = 0
    @State private var rightWidth: CGFloat = 0
    @State private var programmatic: [Double?] = [nil, nil]
    @FocusState private var focus: SplitPane?

    private var lh: CGFloat { SplitDiffMetrics.rowHeight }

    public var body: some View {
        VStack(spacing: 0) {
            head
            GeometryReader { geo in
                let paneWidth = max((geo.size.width - SplitDiffMetrics.connectorWidth - SplitDiffMetrics.rulerWidth) / 2, 0)
                HStack(spacing: 0) {
                    pane(.left, width: paneWidth)
                    connector
                    pane(.right, width: paneWidth)
                    ChangeRuler(ticks: RulerTick.make(split.frags, rows: max(split.left.count, split.right.count)), current: current) { block in jump(to: block) }
                }
            }
        }
        .onKeyPress(.tab, phases: .down) { press in
            guard press.modifiers.contains(.control), press.modifiers.contains(.shift) else { return .ignored }
            focus = focus == .right ? .left : .right
            return .handled
        }
        .onChange(of: current) { _, block in if let block { jump(to: block) } }
        .kitID("diff", "split")
    }

    private var head: some View {
        HStack(spacing: 0) {
            title(sides.left, active: focus == .left)
            Color.clear.frame(width: SplitDiffMetrics.connectorWidth)
            title(sides.right, active: focus == .right)
            Color.clear.frame(width: SplitDiffMetrics.rulerWidth)
        }
        .frame(height: SplitDiffMetrics.headHeight)
        .hairline(.bottom)
    }

    private func title(_ text: String, active: Bool) -> some View {
        KitText(text, .caption, tone: active ? .primary : .tertiary, truncation: .middle)
            .padding(.horizontal, Space.md)
            .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func rows(_ pane: SplitPane) -> [SplitRow] { pane == .left ? split.left : split.right }

    private func pane(_ side: SplitPane, width: CGFloat) -> some View {
        let list = rows(side)
        let content = side == .left ? leftWidth : rightWidth
        return ScrollView([.vertical, .horizontal]) {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(0..<list.count, id: \.self) { i in cell(list[i], index: i, side: side, width: max(width, content)) }
            }
            .frame(width: max(width, content), alignment: .leading)
        }
        .scrollPosition(side == .left ? $leftPos : $rightPos)
        .onScrollGeometryChange(for: CGFloat.self) { $0.contentOffset.y } action: { _, y in scrolled(side, y: y) }
        .onScrollGeometryChange(for: CGFloat.self) { $0.containerSize.height } action: { _, h in viewport = h }
        .frame(width: width)
        .clipped()
        .focusable()
        .focused($focus, equals: side)
        .textSelection(.enabled)
        .kitID("diff", "split", part: side == .left ? "left" : "right")
    }

    @ViewBuilder private func cell(_ row: SplitRow, index: Int, side: SplitPane, width: CGFloat) -> some View {
        let p = theme.palette
        switch row.kind {
        case .gap:
            HStack(spacing: Space.sm) { KitText("\u{22EF}", .monoSmall, tone: .tertiary); Spacer(minLength: 0) }
                .padding(.horizontal, Space.md)
                .frame(width: width, height: lh, alignment: .leading)
        case .pad:
            Rectangle().fill(p.hover.color.opacity(0.5)).frame(width: width, height: lh)
        case .fold:
            Button { onExpand(row.key) } label: {
                HStack(spacing: Space.sm) {
                    KitText("\u{22EF}", .monoSmall, tone: .tertiary)
                    if side == .left { KitText(L.f("diff.fold", row.count), .small, tone: .secondary) }
                    Spacer(minLength: 0)
                }
                .padding(.horizontal, Space.md)
                .frame(width: width, height: lh, alignment: .leading)
                .background(p.hover.color.opacity(0.5))
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(L.f("diff.fold", row.count))
            .kitID("diff", "fold", part: row.key)
        default:
            let isCurrent = current != nil && row.block == current
            CodeLineRow(
                line: SplitRowText.line(row, id: index, number: SplitRowText.number(row, left: side == .left)),
                style: CodeLineStyle(wrap: false), current: nil, selected: isSelected(row, side),
                onSelect: onSelect.map { pick in { _, extend in pick(row, side, extend) } },
                natural: { w in
                    if side == .left { if w > leftWidth { leftWidth = w } } else if w > rightWidth { rightWidth = w }
                }
            )
            .frame(width: width, height: lh, alignment: .leading)
            .background { if isCurrent { Rectangle().fill(p.accent.with(alpha: 0.07).color) } }
            .overlay(alignment: .leading) { if isCurrent { Rectangle().fill(p.accent.color).frame(width: Space.xxs) } }
            .onTapGesture { if let b = row.block { onFocus(b) } }
        }
    }

    private var connector: some View {
        let p = theme.palette
        let visible = DiffCore.visibleFrags(split.frags, lineHeight: Double(lh), top1: Double(leftY), top2: Double(rightY), height: Double(viewport))
        return ZStack(alignment: .topLeading) {
            Canvas { ctx, size in
                for f in visible {
                    let d = DiffCore.connectorPath(f, lineHeight: Double(lh), top1: Double(leftY), top2: Double(rightY), width: Double(size.width))
                    ctx.fill(SvgPath.parse(d), with: .color(tint(f.kind, p).color))
                }
            }
            ForEach(visible, id: \.block) { f in
                if canRevert { revert(f) }
            }
        }
        .frame(width: SplitDiffMetrics.connectorWidth)
        .contentShape(Rectangle())
        .gesture(SpatialTapGesture().onEnded { tap in
            if let f = SplitHit.frag(atY: Double(tap.location.y), frags: split.frags, top1: Double(leftY), top2: Double(rightY)) {
                onFocus(f.block)
                popup = f.block
            }
        })
        .popover(
            isPresented: Binding(get: { popup != nil }, set: { if !$0 { popup = nil } }),
            attachmentAnchor: .rect(.rect(popupRect)), arrowEdge: .trailing
        ) { popupContent(popup ?? 0) }
        .kitID("diff", "split", part: "connector")
    }

    private var popupRect: CGRect {
        guard let b = popup, let f = split.frags.first(where: { $0.block == b }) else { return .zero }
        let y = CGFloat(f.l1Start) * lh - leftY
        return CGRect(x: 0, y: y, width: SplitDiffMetrics.connectorWidth, height: max(CGFloat(f.l1End - f.l1Start), 1) * lh)
    }

    private func revert(_ f: SplitFrag) -> some View {
        let label = revertBlocked ?? L.s("diff.revert")
        let y = CGFloat(f.l2Start) * lh - rightY + max(CGFloat(f.l2End - f.l2Start) - 1, 0) * lh / 2
        return Button { onFocus(f.block); if revertBlocked == nil { onRevert(f.block) } } label: {
            KitIcon(.discard, size: .xs, tone: revertBlocked == nil ? .secondary : .tertiary)
                .frame(width: lh, height: lh)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .offset(x: SplitDiffMetrics.connectorWidth - lh, y: y)
        .help(label)
        .accessibilityLabel(label)
        .kitID("diff", "revert", part: "\(f.block)")
    }

    private func tint(_ kind: DiffBlockKind, _ p: Palette) -> RGBA {
        switch kind {
        case .added: p.done.with(alpha: Dim.DiffAlpha.value(.added, .gutter, dark: p.isDark))
        case .deleted: p.error.with(alpha: Dim.DiffAlpha.value(.removed, .gutter, dark: p.isDark))
        case .modified: p.accent.with(alpha: Dim.DiffAlpha.value(.added, .gutter, dark: p.isDark))
        }
    }

    private func scrolled(_ side: SplitPane, y: CGFloat) {
        let i = side == .left ? 0 : 1
        if side == .left { leftY = y } else { rightY = y }
        if let p = programmatic[i], abs(p - Double(y)) < 1.5 {
            programmatic[i] = nil
            return
        }
        guard viewport > 0 else { return }
        let target = SplitSync.target(
            fromLeft: side == .left, offset: Double(y), viewport: Double(viewport), frags: split.frags,
            leftRows: split.left.count, rightRows: split.right.count
        )
        let otherY = Double(side == .left ? rightY : leftY)
        guard abs(target - otherY) >= 1 else { return }
        move(side == .left ? .right : .left, to: target)
    }

    private func move(_ side: SplitPane, to y: Double) {
        programmatic[side == .left ? 0 : 1] = y
        if side == .left { leftPos.scrollTo(y: CGFloat(y)) } else { rightPos.scrollTo(y: CGFloat(y)) }
    }

    private func jump(to block: Int) {
        guard let f = split.frags.first(where: { $0.block == block }), viewport > 0 else { return }
        move(.left, to: SplitSync.blockTop(f, left: true, viewport: Double(viewport), rows: split.left.count))
        move(.right, to: SplitSync.blockTop(f, left: false, viewport: Double(viewport), rows: split.right.count))
    }
}

public struct ChangeRuler: View {
    @Environment(ThemeStore.self) private var theme
    let ticks: [RulerTick]
    let current: Int?
    let onJump: (Int) -> Void

    public init(ticks: [RulerTick], current: Int? = nil, onJump: @escaping (Int) -> Void) {
        self.ticks = ticks
        self.current = current
        self.onJump = onJump
    }

    public var body: some View {
        let p = theme.palette
        GeometryReader { geo in
            ZStack(alignment: .topLeading) {
                ForEach(ticks) { t in
                    Button { onJump(t.id) } label: {
                        Rectangle()
                            .fill(color(t.kind, p).color)
                            .frame(width: SplitDiffMetrics.rulerWidth - Space.xs, height: max(CGFloat(t.height) * geo.size.height, 3))
                            .overlay { if t.id == current { Rectangle().stroke(p.ink.color, lineWidth: 1) } }
                    }
                    .buttonStyle(.plain)
                    .offset(x: Space.xxs, y: CGFloat(t.top) * geo.size.height)
                    .accessibilityLabel(L.f("diff.change.position", t.id + 1, ticks.count))
                    .kitID("diff", "ruler", part: "\(t.id)")
                }
            }
        }
        .frame(width: SplitDiffMetrics.rulerWidth)
        .hairline(.leading)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("diff.ruler"))
    }

    private func color(_ kind: DiffBlockKind, _ p: Palette) -> RGBA {
        switch kind {
        case .added: p.done
        case .deleted: p.error
        case .modified: p.accent
        }
    }
}
