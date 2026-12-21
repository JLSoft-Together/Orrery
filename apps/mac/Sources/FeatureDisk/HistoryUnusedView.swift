import SwiftUI
import OrreryBridge
import OrreryUI

struct UnusedToolsPanel: View {
    let items: [CoreUnusedItem]

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            SectionLabel(L.s("history.unused.title"))
            KitText(L.f("history.unused.note", items.count), .caption, tone: .tertiary)
            ForEach(items.prefix(HistoryMetrics.unusedMax)) { item in
                HStack(spacing: Space.sm) {
                    KitText(item.name, .small, lines: 1).frame(maxWidth: .infinity, alignment: .leading)
                    KitText(L.s("history.unused.kind.\(item.kind)"), .caption, tone: .secondary)
                    KitText(L.s("history.unused.scope.\(item.scope)"), .caption, tone: .tertiary)
                }
                .frame(height: Size.row)
                .accessibilityElement(children: .ignore)
                .accessibilityLabel(item.name)
                .accessibilityValue(L.f("history.unused.row", L.s("history.unused.kind.\(item.kind)"), L.s("history.unused.scope.\(item.scope)")))
            }
            if items.count > HistoryMetrics.unusedMax {
                KitText(L.f("history.unused.more", items.count - HistoryMetrics.unusedMax), .caption, tone: .tertiary)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .kitID("panel", "history-unused")
    }
}
