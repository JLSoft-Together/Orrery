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
    @State private var pageIndex = 0
    @State private var available: CGFloat = .greatestFiniteMagnitude

    private static let columns: [UsageSortKey] = [.name, .tokens, .cost, .models, .days, .last]

    var body: some View {
        let cols = model.columns.fitted(available: available, gap: Space.sm)
        let shown = UsageProjectSort.sort(UsageProjectSort.filter(rows, search: search), key: key, ascending: ascending)
        let page = UsagePage(index: pageIndex, total: shown.count)
        Card(spacing: Space.sm) {
            HStack(spacing: Space.md) {
                SectionLabel(L.s("usage.projects"))
                Spacer(minLength: Space.md)
                KitTextField(L.s("usage.projectSearch"), text: $search, icon: .search, id: "usage-project-search").frame(width: UsageMetrics.searchWidth)
                IconButton(.refresh, label: L.s("usage.col.reset"), id: "usage-col-reset") { model.columns.reset() }
                    .disabled(model.columns.isDefault)
                IconButton(.list, label: L.s("usage.pickProject"), id: "usage-project-picker") { openPicker() }
            }
            header(cols)
            Hairline()
            if shown.isEmpty {
                KitText(L.s(search.isEmpty ? "usage.emptyPeriod" : "usage.noMatch"), .small, tone: .tertiary).padding(.vertical, Space.md)
            } else {
                KitBigList(page.slice(shown), name: "usage-projects", spacing: 0, scrolls: false, maxHeight: 420) { r in
                    let on = model.project == r.id
                    Button { model.project = on ? nil : r.id } label: { line(r, on: on, cols: cols) }
                        .buttonStyle(.plain)
                        .accessibilityElement(children: .ignore)
                        .accessibilityLabel(UsageProjectSort.name(r.id))
                        .accessibilityValue(UsageA11y.projectValue(r))
                        .accessibilityAddTraits(on ? .isSelected : [])
                        .kitID("row", "usage-project-\(UsageProjectSort.name(r.id))")
                }
                if !page.isSingle { UsagePager(page: page) { pageIndex = $0 } }
            }
        }
        .onChange(of: rows.map(\.id)) { old, new in pageIndex = UsagePage.index(keeping: pageIndex, old: old, new: new) }
        .onChange(of: search) { pageIndex = 0 }
        .onChange(of: key) { pageIndex = 0 }
        .onChange(of: ascending) { pageIndex = 0 }
        .kitID("table", "usage-projects")
    }

    private func header(_ cols: UsageColumnWidths) -> some View {
        HStack(spacing: Space.sm) {
            ForEach(Self.columns, id: \.self) { col in
                let width = cols.width(col)
                let active = key == col
                Button {
                    if active { ascending.toggle() } else { key = col; ascending = UsageProjectSort.defaultAscending(col) }
                } label: {
                    HStack(spacing: Space.xxs) {
                        KitText(L.s("usage.col.\(col.rawValue)"), .caption, tone: active ? .primary : .tertiary)
                        if active { KitIcon(ascending ? .up : .down, size: .sm, tone: .secondary) }
                    }
                    .frame(minWidth: width == nil ? UsageColumnWidths.nameMin : nil, maxWidth: width == nil ? .infinity : width, alignment: col == .name ? .leading : .trailing)
                }
                .buttonStyle(.plain)
                .frame(width: width)
                .overlay(alignment: .leading) {
                    if UsageColumnWidths.fixed(col) {
                        UsageColumnGrip(key: col, widths: $model.columns, available: available, gap: Space.sm).offset(x: -(Space.sm / 2) - (DividerLook.hit / 2)).frame(height: Size.row)
                    }
                }
                .accessibilityLabel(L.s("usage.col.\(col.rawValue)"))
                .accessibilityValue(UsageA11y.sortValue(active: active, ascending: ascending))
                .accessibilityAddTraits(active ? .isSelected : [])
                .kitID("button", "usage-sort-\(col.rawValue)")
            }
        }
        .frame(height: Size.row)
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { available = $0 }
        .accessibilityElement(children: .contain)
    }

    private func line(_ r: CoreProjectRow, on: Bool, cols: UsageColumnWidths) -> some View {
        HStack(spacing: Space.sm) {
            HStack(spacing: Space.sm) {
                KitIcon(on ? .check : .folder, size: .sm, tone: on ? .accent : .tertiary)
                KitText(UsageProjectSort.name(r.id), .small, lines: 1)
            }
            .frame(minWidth: UsageColumnWidths.nameMin, maxWidth: .infinity, alignment: .leading)
            .help(r.id)
            KitText(Format.tokens(r.tokens), .monoSmall, tone: .secondary).frame(width: cols.width(.tokens), alignment: .trailing)
            HStack(spacing: Space.xxs) {
                if r.unpriced > 0 { KitIcon(.info, size: .sm, tone: .status(.waiting)) }
                KitText(r.unpriced > 0 && r.row.cost == 0 ? L.s("usage.noPrice") : UsageMoney.text(r.row.cost), .monoSmall, tone: .secondary)
            }
            .frame(width: cols.width(.cost), alignment: .trailing)
            KitText(String(r.models), .monoSmall, tone: .secondary).frame(width: cols.width(.models), alignment: .trailing)
            KitText(String(r.activeDays), .monoSmall, tone: .secondary).frame(width: cols.width(.days), alignment: .trailing)
            KitText(UsageText.day(r.lastDay), .monoSmall, tone: .secondary).frame(width: cols.width(.last), alignment: .trailing)
        }
        .frame(height: Size.row)
        .contentShape(Rectangle())
    }
}
