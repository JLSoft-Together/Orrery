import SwiftUI
import OrreryBridge
import OrreryUI

public struct CmdHistPicker: View {
    @State private var model: CmdHistModel
    let insert: (String) -> Void
    let dismiss: () -> Void

    public init(model: CmdHistModel, insert: @escaping (String) -> Void, dismiss: @escaping () -> Void) {
        _model = State(initialValue: model)
        self.insert = insert
        self.dismiss = dismiss
    }

    public var body: some View {
        SizedDialog(.history, title: L.s("term.hist.title"), size: Size.pickerDialog, dismiss: dismiss) {
            VStack(alignment: .leading, spacing: Space.md) {
                KitTextField(L.s("term.hist.search"), text: $model.query, icon: .search, autoFocus: true, onKey: handle)
                    .padding(.horizontal, Space.x3)
                    .padding(.top, Space.xl)
                content
            }
        } footer: {
            KeyHint("↑↓")
            KitText(L.s("tools.picker.navigate"), .small, tone: .tertiary)
            KeyHint("↩")
            KitText(L.s("term.hist.insertHint"), .small, tone: .tertiary)
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), key: .cancel, action: dismiss)
        }
        .task { await model.load() }
    }

    @ViewBuilder private var content: some View {
        switch model.phase {
        case .idle, .loading:
            ShimmerRows(count: 5).padding(Space.x3)
        case .noProject:
            EmptyState(.history, title: L.s("term.hist.noProject.title"), message: L.s("term.hist.noProject.message"))
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        case .failed(let key):
            VStack(alignment: .leading, spacing: Space.md) {
                InlineNote(L.s("term.hist.error"), tone: .status(.error), icon: .toolFailed)
                KitText(L.s(key), .small, tone: .tertiary)
                KitButton(L.s("action.retry"), icon: .refresh) { Task { await model.load() } }
            }
            .padding(.horizontal, Space.x3)
        case .ready:
            list(model.rows)
        }
    }

    @ViewBuilder private func list(_ rows: [CmdHistEntry]) -> some View {
        if model.items.isEmpty {
            EmptyState(.history, title: L.s("term.hist.empty.title"), message: L.s("term.hist.empty.message"))
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else if rows.isEmpty {
            EmptyState(.search, title: L.s("term.hist.noMatch.title"), message: L.s("term.hist.noMatch.message"))
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            ScrollViewReader { proxy in
                ScrollView(.vertical) {
                    LazyVStack(spacing: Space.xxs) {
                        ForEach(Array(rows.enumerated()), id: \.element.id) { i, e in
                            row(e, selected: i == model.selected) { model.select(i); choose(e) }
                        }
                    }
                    .padding(.horizontal, Space.md)
                }
                .onChange(of: model.selected) { _, i in
                    if rows.indices.contains(i) { proxy.scrollTo(rows[i].id) }
                }
            }
        }
    }

    private func row(_ e: CmdHistEntry, selected: Bool, tap: @escaping () -> Void) -> some View {
        ListRow(e.summary, selected: selected, onTap: tap) {
            KitIcon(e.failed ? .toolFailed : .checkOn, size: .md, tone: .status(e.failed ? .error : .done))
        } extra: {
            KitText(L.f("term.hist.exit", e.code), .small, tone: .status(e.failed ? .error : .done))
        } trailing: {
            AgeText(date: e.date)
        }
        .id(e.id)
    }

    private func handle(_ key: FieldKey) -> Bool {
        switch key {
        case .up: model.move(-1)
        case .down: model.move(1)
        case .submit: if let e = model.current { choose(e) }
        case .cancel: dismiss()
        default: return false
        }
        return true
    }

    private func choose(_ e: CmdHistEntry) {
        insert(e.cmd)
        dismiss()
    }
}
