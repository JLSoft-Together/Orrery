import SwiftUI
import OrreryBridge
import OrreryUI

struct UsageProjectTable: View {
    @Bindable var model: UsageModel
    let rows: [CoreProjectRow]
    let openPicker: () -> Void
    @State private var search = ""
    @State private var key: UsageSortKey = .tokens
    @State private var ascending = false

    private static let columns: [(UsageSortKey, CGFloat?)] = [(.name, nil), (.tokens, Size.statColumn), (.cost, Size.statColumn), (.models, 56), (.days, 56), (.last, 84)]

    var body: some View {
        let shown = UsageProjectSort.sort(UsageProjectSort.filter(rows, search: search), key: key, ascending: ascending)
        Card(spacing: Space.sm) {
            HStack(spacing: Space.md) {
                SectionLabel(L.s("usage.projects"))
                Spacer(minLength: Space.md)
                KitTextField(L.s("usage.projectSearch"), text: $search, icon: .search, id: "usage-project-search").frame(width: 200)
                IconButton(.list, label: L.s("usage.pickProject"), id: "usage-project-picker") { openPicker() }
            }
            header
            Hairline()
            if shown.isEmpty {
                KitText(L.s(search.isEmpty ? "usage.emptyPeriod" : "usage.noMatch"), .small, tone: .tertiary).padding(.vertical, Space.md)
            } else {
                KitBigList(shown, name: "usage-projects", spacing: 0, scrolls: false, maxHeight: 420) { r in
                    let on = model.project == r.id
                    Button { model.project = on ? nil : r.id } label: { line(r, on: on) }
                        .buttonStyle(.plain)
                        .accessibilityElement(children: .combine)
                        .accessibilityAddTraits(on ? .isSelected : [])
                        .kitID("row", "usage-project-\(UsageProjectSort.name(r.id))")
                }
            }
        }
        .kitID("table", "usage-projects")
    }

    private var header: some View {
        HStack(spacing: Space.sm) {
            ForEach(Self.columns, id: \.0) { col, width in
                let active = key == col
                Button {
                    if active { ascending.toggle() } else { key = col; ascending = UsageProjectSort.defaultAscending(col) }
                } label: {
                    HStack(spacing: Space.xxs) {
                        KitText(L.s("usage.col.\(col.rawValue)"), .caption, tone: active ? .primary : .tertiary)
                        if active { KitIcon(ascending ? .up : .down, size: .sm, tone: .secondary) }
                    }
                    .frame(maxWidth: width == nil ? .infinity : width, alignment: col == .name ? .leading : .trailing)
                }
                .buttonStyle(.plain)
                .frame(width: width)
                .accessibilityLabel(L.s("usage.col.\(col.rawValue)"))
                .accessibilityAddTraits(active ? .isSelected : [])
                .kitID("button", "usage-sort-\(col.rawValue)")
            }
        }
        .frame(height: Size.row)
        .accessibilityElement(children: .contain)
    }

    private func line(_ r: CoreProjectRow, on: Bool) -> some View {
        HStack(spacing: Space.sm) {
            HStack(spacing: Space.sm) {
                KitIcon(on ? .check : .folder, size: .sm, tone: on ? .accent : .tertiary)
                KitText(UsageProjectSort.name(r.id), .small, lines: 1)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .help(r.id)
            KitText(Format.tokens(r.tokens), .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .trailing)
            HStack(spacing: Space.xxs) {
                if r.unpriced > 0 { KitIcon(.info, size: .sm, tone: .status(.waiting)) }
                KitText(r.unpriced > 0 && r.row.cost == 0 ? L.s("usage.noPrice") : UsageMoney.text(r.row.cost), .monoSmall, tone: .secondary)
            }
            .frame(width: Size.statColumn, alignment: .trailing)
            KitText(String(r.models), .monoSmall, tone: .secondary).frame(width: 56, alignment: .trailing)
            KitText(String(r.activeDays), .monoSmall, tone: .secondary).frame(width: 56, alignment: .trailing)
            KitText(UsageText.day(r.lastDay), .monoSmall, tone: .secondary).frame(width: 84, alignment: .trailing)
        }
        .frame(height: Size.row)
        .contentShape(Rectangle())
    }
}
