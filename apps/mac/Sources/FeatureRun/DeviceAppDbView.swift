import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceAppDbView: View {
    @Bindable var model: DeviceAppDataModel
    let tables: [DbTable]
    let frames: Int

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            if frames > 0 { KitText(L.f("devtools.data.walFrames", frames), .caption, tone: .tertiary) }
            if model.dbView.table != nil || model.dbView.showQuery { rowsArea } else { tableList }
        }
    }

    private var tableList: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            HStack {
                KitText(L.s("devtools.data.db.readOnly"), .caption, tone: .tertiary, lines: 2).frame(maxWidth: .infinity, alignment: .leading)
                KitButton(L.s("devtools.data.db.query"), icon: .search, id: "device-app-data-query-open") { model.showQuery() }
            }
            ScrollView(.vertical) {
                Card(spacing: 0) {
                    ForEach(tables) { t in
                        HStack(spacing: Space.md) {
                            KitIcon(.list, tone: .secondary)
                            KitText(t.name, .body).frame(maxWidth: .infinity, alignment: .leading)
                            Chip(t.type, tone: .secondary)
                            KitText(t.rows.map { L.f("devtools.data.rows", ToolInt.count($0)) } ?? "-", .small, tone: .tertiary)
                            KitButton(L.s("devtools.data.open"), icon: .read, id: "device-app-data-table-\(t.name)") { Task { await model.openTable(t.name) } }
                        }
                        .frame(minHeight: Size.row)
                        .padding(.horizontal, Space.md)
                        .accessibilityElement(children: .contain)
                    }
                }
            }
            .frame(maxHeight: DeviceToolLayout.bodyHeight)
        }
    }

    private var rowsArea: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(spacing: Space.md) {
                IconButton(.up, label: L.s("devtools.data.db.tables"), id: "device-app-data-tables") { model.closeTable() }
                KitText(model.dbView.table ?? L.s("devtools.data.db.query"), .bodyStrong, lines: 1).frame(maxWidth: .infinity, alignment: .leading)
                KitToggle(L.s("devtools.data.db.reveal"), id: "device-app-data-db-reveal", showsLabel: true, isOn: $model.dbView.revealSensitive)
            }
            if model.dbView.showQuery { queryBar }
            result
            if model.dbView.table != nil { pager }
        }
    }

    private var queryBar: some View {
        HStack(spacing: Space.md) {
            KitTextField(L.s("devtools.data.db.sqlPlaceholder"), text: $model.dbView.sql, icon: .search, id: "device-app-data-sql") { Task { await model.runQuery() } }
            KitButton(L.s("devtools.data.db.run"), icon: .run, variant: .primary, disabled: model.dbView.sql.trimmingCharacters(in: .whitespaces).isEmpty || model.dbView.rows == .loading, id: "device-app-data-sql-run") { Task { await model.runQuery() } }
        }
    }

    @ViewBuilder private var result: some View {
        switch model.dbView.rows {
        case .idle:
            if model.dbView.showQuery { KitText(L.s("devtools.data.db.queryHint"), .caption, tone: .tertiary, lines: 2) }
        case .loading:
            ToolLoading(rows: 4, id: "device-app-data-rows")
        case .failed(let m):
            ToolFailure(message: m, id: "device-app-data-rows") { Task { if let t = model.dbView.table { await model.openTable(t, page: model.dbView.page) } else { await model.runQuery() } } }
        case .ready(let r):
            if r.rows.isEmpty {
                EmptyState(.list, title: L.s("devtools.data.db.empty.title"), message: L.s("devtools.data.db.empty.message"))
                    .frame(height: DeviceToolLayout.bodyHeight / 3)
            } else {
                records(r)
            }
        }
    }

    private func records(_ r: DbRows) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            ScrollView(.vertical) {
                LazyVStack(alignment: .leading, spacing: Space.sm) {
                    ForEach(Array(r.rows.enumerated()), id: \.offset) { i, row in record(i, r.columns, row) }
                }
            }
            .frame(maxHeight: DeviceToolLayout.bodyHeight)
            .kitID("list", "device-app-data-records")
            if r.truncated { KitText(L.s("devtools.data.db.truncated"), .caption, tone: .tertiary) }
        }
    }

    private func record(_ i: Int, _ columns: [String], _ row: [DbCell]) -> some View {
        Card(spacing: Space.xxs) {
            ForEach(Array(row.enumerated()), id: \.offset) { c, cell in
                let col = c < columns.count ? columns[c] : "#\(c)"
                HStack(alignment: .top, spacing: Space.md) {
                    KitText(col, .caption, tone: .secondary).frame(width: DeviceToolLayout.labelColumn, alignment: .leading)
                    KitText(masked(col, cell), .caption, lines: 3, truncation: .middle).frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
        .padding(.horizontal, Space.xs)
        .accessibilityElement(children: .combine)
        .accessibilityLabel(L.f("devtools.data.db.rowLabel", model.dbView.page * DbRules.pageSize + i + 1))
    }

    private func masked(_ column: String, _ cell: DbCell) -> String {
        if case .null = cell { return cell.shown }
        guard DbRules.isSensitive(column: column), !model.dbView.revealSensitive else { return cell.shown }
        return String(repeating: "\u{2022}", count: 8)
    }

    private var pager: some View {
        let total = model.dbView.rows.value?.total
        let last = DbRules.lastPage(total: total)
        return HStack(spacing: Space.md) {
            IconButton(.chevronLeft, label: L.s("devtools.data.db.prev"), id: "device-app-data-prev") { Task { await model.turnPage(-1) } }
                .disabled(model.dbView.page == 0 || model.dbView.rows == .loading)
            KitText(L.f("devtools.data.db.page", model.dbView.page + 1, (last ?? model.dbView.page) + 1), .small, tone: .secondary)
            IconButton(.chevronRight, label: L.s("devtools.data.db.next"), id: "device-app-data-next") { Task { await model.turnPage(1) } }
                .disabled(last.map { model.dbView.page >= $0 } ?? true || model.dbView.rows == .loading)
            Spacer(minLength: 0)
            if let t = total { KitText(L.f("devtools.data.rows", ToolInt.count(t)), .caption, tone: .tertiary) }
        }
    }
}
