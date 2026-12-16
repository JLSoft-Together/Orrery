import SwiftUI

public struct KitBigList<Item: Identifiable, Row: View>: View where Item.ID: Hashable & Sendable {
    let items: [Item]
    let name: String
    let spacing: CGFloat
    let rowHeight: CGFloat
    let anchorBottom: Bool
    let feedback: FeedbackPhase
    let threshold: Int
    let maxHeight: CGFloat?
    let scrolls: Bool
    let menu: (Item) -> [KitMenuAction]
    let row: (Item) -> Row

    public init(
        _ items: [Item], name: String, spacing: CGFloat = Space.xxs, rowHeight: CGFloat = Size.row, anchorBottom: Bool = false,
        feedback: FeedbackPhase = .none, threshold: Int = KitListThreshold.tableAbove, scrolls: Bool = true, maxHeight: CGFloat? = nil,
        menu: @escaping (Item) -> [KitMenuAction] = { _ in [] }, @ViewBuilder row: @escaping (Item) -> Row
    ) {
        self.scrolls = scrolls
        self.maxHeight = maxHeight
        self.items = items
        self.name = name
        self.spacing = spacing
        self.rowHeight = rowHeight
        self.anchorBottom = anchorBottom
        self.feedback = feedback
        self.threshold = threshold
        self.menu = menu
        self.row = row
    }

    public var body: some View {
        if KitListThreshold.usesTable(count: items.count, above: threshold) {
            KitTable(items, name: name, rowHeight: rowHeight + spacing, anchorBottom: anchorBottom, menu: menu) { item, _ in
                row(item).padding(.vertical, spacing / 2)
            }
            .frame(height: maxHeight.map { min(CGFloat(items.count) * (rowHeight + spacing), $0) })
            .opacity(feedback.disablesInput ? 0.6 : 1)
            .allowsHitTesting(!feedback.disablesInput)
            .overlay(alignment: .topTrailing) {
                if feedback.hasIndicator { Spinner("list", size: .sm, tone: .secondary).padding(Space.md) }
            }
        } else if !scrolls {
            LazyVStack(spacing: spacing) {
                ForEach(items) { row($0) }
            }
        } else {
            KitList(items, spacing: spacing, anchorBottom: anchorBottom, feedback: feedback, row: row)
        }
    }
}
