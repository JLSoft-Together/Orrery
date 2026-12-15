import SwiftUI

public struct ListRow<Leading: View, Trailing: View>: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hovering = false
    let title: String
    let depth: Int
    let fold: Bool?
    let selected: Bool
    let strong: Bool
    let onTap: () -> Void
    let onFold: () -> Void
    let leading: Leading
    let trailing: Trailing

    public init(
        _ title: String, depth: Int = 0, fold: Bool? = nil, selected: Bool = false, strong: Bool = false,
        onTap: @escaping () -> Void, onFold: @escaping () -> Void = {},
        @ViewBuilder leading: () -> Leading, @ViewBuilder trailing: () -> Trailing
    ) {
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

    public var body: some View {
        let p = theme.palette
        HStack(spacing: Space.sm) {
            Color.clear.frame(width: CGFloat(depth) * Size.indent)
            if let fold {
                Button(action: onFold) {
                    KitIcon(.chevronDown, size: .xs, tone: .tertiary, weight: .semibold)
                        .rotationEffect(.degrees(fold ? 0 : -90))
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(L.s(fold ? "rail.collapse" : "rail.expand"))
            } else if depth > 0 {
                Color.clear.frame(width: IconSize.xs.rawValue + 4)
            }
            leading
            KitText(title, .body, tone: selected || strong ? .primary : .secondary)
                .frame(maxWidth: .infinity, alignment: .leading)
            trailing
        }
        .padding(.horizontal, Space.md)
        .frame(height: Size.row)
        .background(RoundedRectangle(cornerRadius: Radius.control).fill((selected ? p.selected : hovering ? p.hover : RGBA(0, alpha: 0)).color))
        .overlay(alignment: .leading) { guides(p) }
        .contentShape(Rectangle())
        .onTapGesture(perform: onTap)
        .onHover { hovering = $0 }
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(selected ? [.isButton, .isSelected] : .isButton)
    }

    private func guides(_ p: Palette) -> some View {
        ZStack(alignment: .leading) {
            ForEach(0..<max(depth, 0), id: \.self) { i in
                Rectangle().fill(p.line.color).frame(width: Size.seam)
                    .offset(x: Space.md + (IconSize.xs.rawValue + 4) / 2 + CGFloat(i) * Size.indent)
            }
        }
        .allowsHitTesting(false)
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
    let row: (Item) -> Row

    public init(_ items: [Item], spacing: CGFloat = Space.xxs, anchorBottom: Bool = false, @ViewBuilder row: @escaping (Item) -> Row) {
        self.items = items
        self.spacing = spacing
        self.anchorBottom = anchorBottom
        self.row = row
    }

    public var body: some View {
        ScrollView(.vertical) {
            LazyVStack(alignment: .leading, spacing: spacing) {
                ForEach(items) { row($0) }
            }
        }
        .defaultScrollAnchor(anchorBottom ? .bottom : .top)
        .scrollIndicators(.automatic)
    }
}
