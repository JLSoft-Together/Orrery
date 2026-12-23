import SwiftUI

public struct Card<Content: View>: View {
    @Environment(ThemeStore.self) private var theme
    let tint: Tone?
    let outline: Tone?
    let selected: Bool
    let spacing: CGFloat
    let content: Content

    public init(tint: Tone? = nil, outline: Tone? = nil, selected: Bool = false, spacing: CGFloat = Space.md, @ViewBuilder content: () -> Content) {
        self.tint = tint
        self.outline = outline
        self.selected = selected
        self.spacing = spacing
        self.content = content()
    }

    public var body: some View {
        let p = theme.palette
        let base = p.raised
        let fill = tint.map { $0.rgba(p).with(alpha: 0.08).over(base) } ?? base
        let stroke = selected ? p.accent : outline.map { $0.rgba(p).with(alpha: 0.7) } ?? p.line2
        VStack(alignment: .leading, spacing: spacing) { content }
            .padding(.horizontal, Space.xl)
            .padding(.vertical, Space.lg)
            .frame(maxWidth: .infinity, alignment: .leading)
            .modifier(ShapeCardModifier(fill: fill, stroke: stroke, lineWidth: selected || outline != nil ? Size.focusRing / 2 + 0.5 : Size.seam, forceStroke: selected || outline != nil))
            .accessibilityElement(children: .contain)
            .toneA11y(outline ?? tint)
            .accessibilityAddTraits(selected ? .isSelected : [])
    }
}

public struct CodeBlock: View {
    @Environment(ThemeStore.self) private var theme
    let text: String

    public init(_ text: String) {
        self.text = text
    }

    public var body: some View {
        let p = theme.palette
        let shape = KitShape.control
        KitText(text, .mono, lines: 4, truncation: .middle)
            .textSelection(.enabled)
            .padding(.horizontal, Space.lg)
            .padding(.vertical, Space.sm)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(p.sunken.color, in: shape)
            .overlay(shape.strokeBorder(p.line.color))
    }
}

public struct FilterChip: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let title: String
    let count: Int?
    let icon: Icon?
    let selected: Bool
    let action: () -> Void

    public init(_ title: String, count: Int? = nil, icon: Icon? = nil, selected: Bool, action: @escaping () -> Void) {
        self.title = title
        self.count = count
        self.icon = icon
        self.selected = selected
        self.action = action
    }

    public var body: some View {
        let p = theme.palette
        Button(action: action) {
            HStack(spacing: Space.sm) {
                if let icon { KitIcon(icon, size: .sm, tone: selected ? .primary : .secondary) }
                KitText(title, .small, tone: selected ? .primary : .secondary)
                if let count { KitText(String(count), .small, tone: .tertiary) }
            }
            .padding(.horizontal, Space.lg)
            .frame(height: Size.chip + 2)
            .shapeChrome(Capsule(), fill: selected ? p.selected : hovering ? p.hover : RGBA(0, alpha: 0), stroke: p.line2)
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .dialogStop(outline: Capsule(), press: action)
        .onHover { hovering = $0 }
        .fixedSize()
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}

public struct ToneChip: View {
    @Environment(ThemeStore.self) private var theme
    let text: String
    let icon: Icon?
    let tone: Tone

    public init(_ text: String, icon: Icon? = nil, tone: Tone) {
        self.text = text
        self.icon = icon
        self.tone = tone
    }

    public var body: some View {
        let c = tone.rgba(theme.palette)
        HStack(spacing: Space.xs) {
            if let icon { KitIcon(icon, size: .sm, tone: tone) }
            KitText(text, .smallStrong, tone: tone)
        }
        .padding(.horizontal, Space.md)
        .frame(height: Size.chip)
        .shapeChrome(Capsule(), fill: RGBA(0, alpha: 0), stroke: c)
        .fixedSize()
    }
}

public struct FlowRow: Layout {
    let spacing: CGFloat

    public init(spacing: CGFloat = Space.sm) {
        self.spacing = spacing
    }

    public func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let rows = arrange(subviews, width: proposal.width ?? .infinity)
        let width = rows.map { $0.width }.max() ?? 0
        let height = rows.reduce(0) { $0 + $1.height } + spacing * CGFloat(max(rows.count - 1, 0))
        return CGSize(width: proposal.width ?? width, height: height)
    }

    public func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var y = bounds.minY
        for row in arrange(subviews, width: bounds.width) {
            var x = bounds.minX
            for i in row.items {
                let size = subviews[i].sizeThatFits(.unspecified)
                subviews[i].place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(size))
                x += size.width + spacing
            }
            y += row.height + spacing
        }
    }

    struct Row {
        var items: [Int] = []
        var width: CGFloat = 0
        var height: CGFloat = 0
    }

    func arrange(_ subviews: Subviews, width: CGFloat) -> [Row] {
        var rows: [Row] = []
        var current = Row()
        for i in subviews.indices {
            let size = subviews[i].sizeThatFits(.unspecified)
            let next = current.items.isEmpty ? size.width : current.width + spacing + size.width
            if next > width, !current.items.isEmpty {
                rows.append(current)
                current = Row()
            }
            current.width = current.items.isEmpty ? size.width : current.width + spacing + size.width
            current.height = max(current.height, size.height)
            current.items.append(i)
        }
        if !current.items.isEmpty { rows.append(current) }
        return rows
    }
}

public struct PageHeader<Trailing: View>: View {
    let icon: Icon
    let title: String
    let trailing: Trailing

    public init(_ icon: Icon, title: String, @ViewBuilder trailing: () -> Trailing) {
        self.icon = icon
        self.title = title
        self.trailing = trailing()
    }

    public var body: some View {
        HStack(spacing: Space.lg) {
            KitIcon(icon, size: .lg, tone: .secondary)
            KitText(title, .title).accessibilityAddTraits(.isHeader)
            trailing
        }
        .padding(.horizontal, Space.xxl + Space.xxs)
        .frame(height: Size.pageHead)
        .frame(maxWidth: .infinity, alignment: .leading)
        .kitSurface(.chrome)
        .hairline(.bottom)
    }
}
