import SwiftUI
import OrreryBridge
import OrreryUI

struct NavTabs: View {
    let model: FilesModel

    private func select(_ tab: NavTab) {
        Task { await model.show(tab) }
    }

    var body: some View {
        Segmented(
            NavTab.allCases.map { ($0, L.s("m8.nav.\($0.rawValue)")) },
            selection: Binding(get: { model.navTab }, set: { select($0) }),
            label: L.s("m8.nav.label"), id: "files-nav"
        )
        .padding(.horizontal, Space.sm)
        .padding(.vertical, Space.xs)
        .hairline(.bottom)
    }
}

struct FinderPanel: View {
    let model: FilesModel
    @Bindable var finder: FinderModel

    var body: some View {
        VStack(spacing: 0) {
            controls
                .padding(.horizontal, Space.sm)
                .padding(.vertical, Space.xs)
            status
            results.frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    @ViewBuilder private var controls: some View {
        if model.navTab == .todo {
            VStack(alignment: .leading, spacing: Space.xs) {
                HStack(spacing: Space.xs) {
                    FilterChip(L.s("m8.todo.all"), selected: finder.tag == nil) { finder.pick(tag: nil) }
                    ForEach(FinderModel.tags.prefix(2), id: \.self) { tag in chip(tag) }
                }
                HStack(spacing: Space.xs) {
                    ForEach(FinderModel.tags.dropFirst(2), id: \.self) { tag in chip(tag) }
                    Spacer(minLength: 0)
                    IconButton(.refresh, label: L.s("m8.todo.rescan"), id: "files-todo-rescan") { Task { await finder.scanTodos() } }
                }
            }
        } else {
            VStack(alignment: .leading, spacing: Space.xs) {
                KitTextField(L.s("m8.find.hint"), text: $finder.text, icon: .search, id: "files-find") { Task { await finder.search() } }
                HStack(spacing: Space.xs) {
                    FilterChip(L.s("m8.find.case"), selected: finder.caseSensitive) { finder.caseSensitive.toggle() }
                    FilterChip(L.s("m8.find.word"), selected: finder.word) { finder.word.toggle() }
                    FilterChip(L.s("m8.find.regex"), selected: finder.regex) { finder.regex.toggle() }
                }
                HStack(spacing: Space.xs) {
                    KitButton(L.s("m8.find.run"), icon: .search, variant: .primary, disabled: finder.text.isEmpty, id: "files-find-run") { Task { await finder.search() } }
                    if finder.phase == .busy {
                        KitButton(L.s("m8.find.stop"), variant: .ghost, id: "files-find-stop") { finder.cancel() }
                    }
                }
            }
        }
    }

    private func chip(_ tag: String) -> some View {
        FilterChip(tag, selected: finder.tag == tag) { finder.pick(tag: tag) }
    }

    @ViewBuilder private var status: some View {
        if finder.phase == .done {
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(L.f("m8.find.summary", finder.result.matches.count, finder.files), .caption, tone: .tertiary)
                if finder.result.truncated { KitText(L.s("m8.find.truncated"), .caption, tone: .status(.waiting), lines: 3) }
                if finder.result.skippedLarge > 0 { KitText(L.f("m8.find.skipped", finder.result.skippedLarge), .caption, tone: .tertiary, lines: 3) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.horizontal, Space.md)
            .padding(.bottom, Space.xs)
        }
    }

    @ViewBuilder private var results: some View {
        switch finder.phase {
        case .idle:
            EmptyState(.search, title: L.s("m8.find.idle.title"), message: L.s("m8.find.idle.message"))
        case .busy:
            ShimmerRows().padding(Space.md).frame(maxHeight: .infinity, alignment: .top)
        case .failed(let key):
            EmptyState(.error, title: L.s("m8.find.failed"), message: L.s(key)) {
                KitButton(L.s("action.retry"), icon: .refresh, id: "files-find-retry") {
                    Task { if model.navTab == .todo { await finder.scanTodos() } else { await finder.search() } }
                }
            }
        case .done:
            if finder.rows.isEmpty {
                EmptyState(.search, title: L.s("m8.find.none"), message: model.root)
            } else {
                KitBigList(finder.rows, name: "files-find", spacing: Space.xxs) { row in
                    FinderRow(model: model, finder: finder, row: row)
                }
                .padding(Space.sm)
            }
        }
    }
}

struct FinderRow: View {
    let model: FilesModel
    let finder: FinderModel
    let row: FindRow

    var body: some View {
        if let match = row.match {
            ListRow(
                match.text.trimmingCharacters(in: .whitespaces), depth: 1, fold: nil, selected: false, style: .files,
                onTap: { Task { await model.open(match: match) } }, onFold: {}
            ) {
                KitText("\(match.line)", .monoSmall, tone: .tertiary).fixedSize()
            } trailing: {
                EmptyView()
            }
            .help(match.path)
        } else {
            ListRow(
                row.path, depth: 0, fold: !finder.collapsed.contains(row.path), selected: false, style: .files,
                onTap: { finder.toggle(row.path) }, onFold: { finder.toggle(row.path) }
            ) {
                KitIcon(.file, size: .md, tone: .tertiary)
            } trailing: {
                KitText("\(row.count)", .monoSmall, tone: .tertiary).fixedSize()
            }
            .help(row.path)
        }
    }
}

struct OutlinePanel: View {
    let model: FilesModel

    var body: some View {
        content
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .task(id: model.outlineStamp) {
                if model.edit != nil { await FilesModel.settle() }
                guard !Task.isCancelled else { return }
                await model.refreshOutline()
            }
    }

    @ViewBuilder private var content: some View {
        if let path = model.openPath, model.hasText {
            if CodeOutline.grammar(path) == nil {
                EmptyState(.file, title: L.s("m8.outline.title"), message: L.s("m8.outline.unsupported"))
            } else if let items = model.outline {
                if items.isEmpty {
                    EmptyState(.file, title: L.s("m8.outline.title"), message: L.s("m8.outline.empty"))
                } else {
                    KitBigList(items.enumerated().map { OutlineRow(id: $0.offset, item: $0.element) }, name: "files-outline", spacing: Space.xxs) { row in
                        outlineRow(row.item, path: path)
                    }
                    .padding(Space.sm)
                }
            } else {
                ShimmerRows().padding(Space.md).frame(maxHeight: .infinity, alignment: .top)
            }
        } else {
            EmptyState(.file, title: L.s("m8.outline.title"), message: L.s("m8.outline.noFile"))
        }
    }

    private func outlineRow(_ item: OutlineItem, path: String) -> some View {
        ListRow(
            item.name, depth: min(item.depth, 8), fold: nil, selected: false, style: .files,
            onTap: { Task { await model.jump(path: path, line: item.line) } }, onFold: {}
        ) {
            KitIcon(Self.icon(item.kind), size: .md, tone: .tertiary)
        } trailing: {
            KitText("\(item.line)", .monoSmall, tone: .tertiary).fixedSize()
        }
        .contextMenu {
            Button(L.s("m8.goto.definition")) { Task { await model.lookUp(item.name, definition: true) } }
            Button(L.s("m8.goto.usages")) { Task { await model.lookUp(item.name, definition: false) } }
        }
    }

    static func icon(_ kind: SymbolKind) -> Icon {
        switch kind {
        case .klass, .type: .file
        case .function, .method, .selector: .edit
        case .heading, .key: .wrap
        }
    }
}

struct OutlineRow: Identifiable, Equatable {
    var id: Int
    var item: OutlineItem
}
