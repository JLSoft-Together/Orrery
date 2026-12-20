import SwiftUI
import OrreryBridge
import OrreryUI

struct GitLogTable: View {
    @Bindable var model: GitLogModel

    var body: some View {
        content
            .overlay(alignment: .bottom) { footer }
            .accessibilityElement(children: .contain)
            .kitID("pane", "git.log.table")
    }

    @ViewBuilder private var content: some View {
        if model.snap.loading && model.rows.isEmpty {
            ShimmerRows().padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
        } else if let e = model.snap.pageError {
            failure(e)
        } else if model.empty == .repo {
            EmptyState(.branch, title: L.s("log.table.emptyRepo"), message: "")
        } else if model.empty == .filtered {
            EmptyState(.search, title: L.s("log.table.empty"), message: L.s("log.filter.flatNote")) {
                KitButton(L.s("log.filter.clear"), variant: .secondary, id: "git.log.empty.clear") { model.clearFilters() }
            }
        } else {
            KitTable(
                model.rows, name: "git.log",
                columns: [KitTableColumn("main"), KitTableColumn("author", width: 130), KitTableColumn("date", width: 140)],
                rowHeight: GitLogMetrics.rowHeight,
                selection: Binding(get: { model.selected }, set: { model.select($0) }),
                onActivate: { model.openCommit($0.hash) },
                menu: { model.commitMenu($0.hash) }
            ) { row, column in
                GitLogCell(row: row, column: column, lanes: model.snap.lanes, head: row.hash == model.headHash) { model.rowAppeared(row.hash) }
            }
        }
    }

    private func failure(_ code: String) -> some View {
        VStack(spacing: Space.md) {
            KitText(L.s("log.error.\(code)"), .body, tone: .secondary, lines: 3)
            if model.filters.hasAny { KitText(L.s("log.table.errorHint"), .small, tone: .tertiary, lines: 3) }
            HStack(spacing: Space.sm) {
                if model.filters.hasAny { KitButton(L.s("log.filter.clear"), id: "git.log.error.clear") { model.clearFilters() } }
                KitButton(L.s("log.table.retry"), id: "git.log.error.retry") { model.reload() }
            }
        }
        .padding(Space.x4)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .accessibilityElement(children: .contain)
        .kitID("pane", "git.log.error")
    }

    @ViewBuilder private var footer: some View {
        if model.snap.loadingMore {
            KitText(L.s("log.table.loadingMore"), .caption, tone: .tertiary).padding(Space.xs)
        } else if let c = model.copied {
            Tag(L.f("log.table.copied", c), tone: .accent).padding(Space.md)
        }
    }
}

struct GitLogCell: View {
    let row: GitLogRow
    let column: String
    let lanes: Int
    let head: Bool
    let appeared: () -> Void

    var body: some View {
        switch column {
        case "author":
            KitText(row.author, .small, tone: .secondary).help("\(row.author) <\(row.email)>")
        case "date":
            KitText(Self.short(row.time), .small, tone: .secondary).help(Self.full(row.time)).monospacedDigit()
        default:
            HStack(spacing: Space.sm) {
                GitGraphCell(row: row.graph, lanes: lanes, head: head, merge: row.merge, height: GitLogMetrics.rowHeight).fixedSize()
                if row.merge { KitIcon(.branch, size: .xs, tone: .tertiary).accessibilityHidden(false).accessibilityLabel(L.s("log.table.merge")) }
                ForEach(Array(row.labels.enumerated()), id: \.offset) { _, l in
                    Tag(l.kind == "head" ? L.s("log.table.head") : l.text, tone: Self.tone(l.kind))
                }
                KitText(row.subject, head ? .smallStrong : .small).help(row.subject)
                Spacer(minLength: 0)
            }
            .onAppear(perform: appeared)
        }
    }

    static func tone(_ kind: String) -> Tone {
        switch kind {
        case "tag": .status(.waiting)
        case "remote": .tertiary
        default: .accent
        }
    }

    static func short(_ t: Int) -> String { Date(timeIntervalSince1970: TimeInterval(t)).formatted(date: .numeric, time: .shortened) }

    static func full(_ t: Int) -> String { Date(timeIntervalSince1970: TimeInterval(t)).formatted(date: .complete, time: .standard) }
}
