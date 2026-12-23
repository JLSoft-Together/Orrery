import SwiftUI
import OrreryBridge

public enum ListRowTint: Sendable, Equatable {
    case standard, rail
}

public struct ListRowStyle: Sendable, Equatable {
    public var height: CGFloat
    public var radius: CGFloat?
    public var text: TypeStyle
    public var tint: ListRowTint

    public init(height: CGFloat = Size.row, radius: CGFloat? = nil, text: TypeStyle = .body, tint: ListRowTint = .standard) {
        self.height = height
        self.radius = radius
        self.text = text
        self.tint = tint
    }

    public static let standard = ListRowStyle()
    public static let railHost = ListRowStyle(height: Dim.Rail.hostRow, radius: Dim.Rail.hostRadius, text: .body, tint: .rail)
    public static let railProject = ListRowStyle(height: Dim.Rail.projectRow, radius: Dim.RailRows.projectRadius, text: .body, tint: .rail)
    public static let railWorktree = ListRowStyle(height: Dim.RailRows.worktree, radius: Dim.Rail.cardRadius, text: .body, tint: .rail)
    public static let railAgent = ListRowStyle(height: Dim.Rail.agentRow, radius: Dim.Rail.agentRadius, text: .small, tint: .rail)
    public static let files = ListRowStyle(height: Dim.Files.row, radius: Dim.Files.rowRadius, text: .small)
}

public struct ListRow<Leading: View, Extra: View, Trailing: View>: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.density) private var density
    @State private var hovering = false
    let title: String
    let depth: Int
    let fold: Bool?
    let selected: Bool
    let strong: Bool
    let style: ListRowStyle
    let onTap: () -> Void
    let onFold: () -> Void
    let leading: Leading
    let extra: Extra
    let trailing: Trailing
    var subtitleText: String?
    var stopsTab = true

    public init(
        _ title: String, depth: Int = 0, fold: Bool? = nil, selected: Bool = false, strong: Bool = false, style: ListRowStyle = .standard,
        onTap: @escaping () -> Void, onFold: @escaping () -> Void = {},
        @ViewBuilder leading: () -> Leading, @ViewBuilder extra: () -> Extra, @ViewBuilder trailing: () -> Trailing
    ) {
        self.style = style
        self.extra = extra()
        self.title = title
        self.depth = depth
        self.fold = fold
        self.selected = selected
        self.strong = strong
        self.onTap = onTap
        self.onFold = onFold
        self.leading = leading()
        self.trailing = trailing()
    }

    private var rowHeight: CGFloat {
        style.tint == .rail ? density.row(style.height) : style.height
    }

    public var body: some View {
        let p = theme.palette
        HStack(spacing: Space.sm) {
            if depth > 0 { Color.clear.frame(width: CGFloat(depth) * Space.treeIndent - Space.sm) }
            if let fold {
                Button(action: onFold) {
                    KitIcon(.chevronDown, size: .xs, tone: .tertiary, weight: .semibold)
                        .rotationEffect(.degrees(fold ? 0 : -90))
                        .frame(width: Size.foldSlot, height: rowHeight)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
                .dialogStop(outline: KitShape.tag, press: onFold)
                .accessibilityLabel(L.s(fold ? "rail.collapse" : "rail.expand"))
            } else if depth > 0 {
                Color.clear.frame(width: Size.foldSlot)
            }
            leading
            TitleFirstLayout(spacing: Space.sm) {
                titleBlock
                HStack(spacing: Space.sm) { extra }.frame(minWidth: 0, maxWidth: .infinity, alignment: .trailing).clipped()
                HStack(spacing: Space.sm) { trailing }
            }
        }
        .padding(.horizontal, Space.md)
        .frame(height: rowHeight)
        .background(rowShape.fill(fillColor(p).color))
        .overlay(alignment: .leading) { guides(p) }
        .overlay { Color.clear.dialogStop(stopsTab, outline: rowShape, press: onTap).allowsHitTesting(false) }
        .contentShape(Rectangle())
        .onTapGesture(perform: onTap)
        .onHover { hovering = $0 }
        .accessibilityElement(children: .combine)
        .accessibilityValue(A11yText.fold(fold) ?? "")
        .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { onTap() }
        .accessibilityAction(named: L.s(fold == true ? "rail.collapse" : "rail.expand")) { if fold != nil { onFold() } }
    }

    @ViewBuilder private var titleBlock: some View {
        let tone: Tone = selected || strong ? .primary : .secondary
        if let subtitleText {
            VStack(alignment: .leading, spacing: Dim.RailRows.worktreeTitleGap) {
                KitText(title, style.text, tone: tone)
                KitText(subtitleText, .tiny, tone: .tertiary)
            }
        } else {
            KitText(title, style.text, tone: tone)
        }
    }

    public func subtitle(_ text: String?) -> ListRow {
        var copy = self
        copy.subtitleText = text
        return copy
    }

    public func tabStop(_ on: Bool) -> ListRow {
        var copy = self
        copy.stopsTab = on
        return copy
    }

    private func fillColor(_ p: Palette) -> RGBA {
        switch style.tint {
        case .standard: selected ? p.selected : hovering ? p.hover : RGBA(0, alpha: 0)
        case .rail: selected ? p.ink.with(alpha: Dim.Tint.selected(dark: p.isDark)) : hovering ? p.ink.with(alpha: Dim.Tint.hover(dark: p.isDark)) : RGBA(0, alpha: 0)
        }
    }

    private var rowShape: AnyShape {
        style.radius.map { AnyShape(RoundedRectangle(cornerRadius: $0, style: .continuous)) } ?? AnyShape(KitShape.control)
    }

    private func guides(_ p: Palette) -> some View {
        ZStack(alignment: .leading) {
            ForEach(0..<max(depth, 0), id: \.self) { i in
                Rectangle().fill(p.line.color).frame(width: Size.seam)
                    .offset(x: TreeMetrics.guideX(level: i))
            }
        }
        .allowsHitTesting(false)
    }
}

extension ListRow where Extra == EmptyView {
    public init(
        _ title: String, depth: Int = 0, fold: Bool? = nil, selected: Bool = false, strong: Bool = false, style: ListRowStyle = .standard,
        onTap: @escaping () -> Void, onFold: @escaping () -> Void = {},
        @ViewBuilder leading: () -> Leading, @ViewBuilder trailing: () -> Trailing
    ) {
        self.init(title, depth: depth, fold: fold, selected: selected, strong: strong, style: style, onTap: onTap, onFold: onFold, leading: leading, extra: { EmptyView() }, trailing: trailing)
    }
}

public enum TreeMetrics {
    public static func chevronX(depth: Int) -> CGFloat {
        Space.md + CGFloat(max(depth, 0)) * Space.treeIndent + Size.foldSlot / 2
    }

    public static func guideX(level: Int) -> CGFloat {
        chevronX(depth: level) - Size.seam / 2
    }

    public static func showsExtra(title: CGFloat, extra: CGFloat, trailing: CGFloat, width: CGFloat, spacing: CGFloat) -> Bool {
        guard extra > 0 else { return false }
        let gaps = spacing * (trailing > 0 ? 2 : 1)
        return title + extra + trailing + gaps <= width
    }
}

struct TitleFirstLayout: Layout {
    let spacing: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let h = subviews.map { $0.sizeThatFits(.unspecified).height }.max() ?? 0
        guard let w = proposal.width else {
            let ws = subviews.map { $0.sizeThatFits(.unspecified).width }
            return CGSize(width: ws.reduce(0, +) + spacing * CGFloat(max(ws.filter { $0 > 0 }.count - 1, 0)), height: h)
        }
        return CGSize(width: w, height: h)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        guard subviews.count == 3 else { return }
        let title = subviews[0].sizeThatFits(.unspecified).width
        let extra = subviews[1].sizeThatFits(.unspecified).width
        let trailing = subviews[2].sizeThatFits(.unspecified).width
        let show = TreeMetrics.showsExtra(title: title, extra: extra, trailing: trailing, width: bounds.width, spacing: spacing)
        var right = bounds.maxX
        if trailing > 0 {
            subviews[2].place(at: CGPoint(x: right, y: bounds.midY), anchor: .trailing, proposal: ProposedViewSize(width: trailing, height: bounds.height))
            right -= trailing + spacing
        }
        if show {
            subviews[1].place(at: CGPoint(x: right, y: bounds.midY), anchor: .trailing, proposal: ProposedViewSize(width: extra, height: bounds.height))
            right -= extra + spacing
        } else {
            subviews[1].place(at: CGPoint(x: bounds.maxX, y: bounds.midY), anchor: .leading, proposal: .zero)
        }
        let titleWidth = max(right - bounds.minX, 0)
        subviews[0].place(at: CGPoint(x: bounds.minX, y: bounds.midY), anchor: .leading, proposal: ProposedViewSize(width: titleWidth, height: bounds.height))
    }
}

public struct SectionLabel: View {
    let text: String

    public init(_ text: String) {
        self.text = text
    }

    public var body: some View {
        KitText(text.uppercased(), .label, tone: .tertiary)
            .tracking(0.3)
            .padding(.horizontal, Space.md)
            .padding(.top, Space.lg)
            .padding(.bottom, Space.xxs)
            .accessibilityAddTraits(.isHeader)
    }
}

public struct KitList<Item: Identifiable, Row: View>: View {
    let items: [Item]
    let spacing: CGFloat
    let anchorBottom: Bool
    let feedback: FeedbackPhase
    let scrollTo: ScrollRequest<Item.ID>?
    let row: (Item) -> Row

    public init(_ items: [Item], spacing: CGFloat = Space.xxs, anchorBottom: Bool = false, feedback: FeedbackPhase = .none, scrollTo: ScrollRequest<Item.ID>? = nil, @ViewBuilder row: @escaping (Item) -> Row) {
        self.scrollTo = scrollTo
        self.feedback = feedback
        self.items = items
        self.spacing = spacing
        self.anchorBottom = anchorBottom
        self.row = row
    }

    public var body: some View {
        ScrollViewReader { proxy in
            ScrollView(.vertical) {
                LazyVStack(alignment: .leading, spacing: spacing) {
                    ForEach(items) { row($0) }
                }
            }
            .defaultScrollAnchor(anchorBottom ? .bottom : .top)
            .onChange(of: scrollTo) { _, request in
                if let request { proxy.scrollTo(request.id, anchor: .top) }
            }
            .task {
                if let scrollTo { proxy.scrollTo(scrollTo.id, anchor: .top) }
            }
        }
        .scrollIndicators(.automatic)
        .opacity(feedback.disablesInput ? 0.6 : 1)
        .allowsHitTesting(!feedback.disablesInput)
        .overlay(alignment: .topTrailing) {
            if feedback.hasIndicator { Spinner("list", size: .sm, tone: .secondary).padding(Space.md) }
        }
    }
}
