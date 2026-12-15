import SwiftUI
import OrreryBridge
import OrreryUI

public struct PromptPickerDialog: View {
    @State private var model: PromptPickerModel
    @State private var notice: [String] = []
    let store: PromptStore
    let insert: (String) -> Void
    let dismiss: () -> Void

    public init(store: PromptStore, vars: PromptVars, insert: @escaping (String) -> Void, dismiss: @escaping () -> Void) {
        self.store = store
        self.insert = insert
        self.dismiss = dismiss
        _model = State(initialValue: PromptPickerModel(store: store, vars: vars))
    }

    public var body: some View {
        let rows = model.rows
        SizedDialog(.prompt, title: L.s("tools.picker.title"), size: Size.pickerDialog, dismiss: dismiss) {
            VStack(alignment: .leading, spacing: Space.md) {
                KitTextField(L.s("tools.picker.search"), text: $model.query, icon: .search, autoFocus: true, onKey: handle)
                    .padding(.horizontal, Space.x3)
                    .padding(.top, Space.xl)
                if !notice.isEmpty {
                    InlineNote(L.f("tools.picker.missing", notice.map { "{\($0)}" }.joined(separator: " ")), tone: .accent, icon: .info) { notice = [] }
                        .padding(.horizontal, Space.x3)
                }
                list(rows)
            }
        } footer: {
            KeyHint("↑↓")
            KitText(L.s("tools.picker.navigate"), .small, tone: .tertiary)
            KeyHint("↩")
            KitText(L.s("tools.picker.insertHint"), .small, tone: .tertiary)
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), key: .cancel, action: dismiss)
        }
        .task { await store.load() }
    }

    @ViewBuilder private func list(_ rows: [Prompt]) -> some View {
        if let e = store.channelError {
            InlineNote(L.s(e.key), tone: .status(.error), icon: .toolFailed).padding(.horizontal, Space.x3)
        }
        if store.loading && rows.isEmpty {
            ShimmerRows(count: 4).padding(Space.x3)
        } else if rows.isEmpty {
            EmptyState(.prompt, title: L.s("tools.picker.empty.title"), message: L.s("tools.picker.empty.message"))
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            ScrollView(.vertical) {
                LazyVStack(spacing: Space.xxs) {
                    ForEach(Array(rows.enumerated()), id: \.element.id) { i, p in
                        ListRow(p.title, selected: i == model.selected, strong: true, onTap: { model.select(i); choose(p) }) {
                            KitIcon(.prompt, size: .md, tone: .secondary)
                        } extra: {
                            KitText(PromptRules.autoTitle(p.body), .small, tone: .tertiary)
                        } trailing: {
                            if model.isDesktopOnly(p) { Tag(L.s("tools.prompt.desktopOnly"), tone: .accent) }
                        }
                    }
                }
                .padding(.horizontal, Space.md)
            }
        }
    }

    private func handle(_ key: FieldKey) -> Bool {
        switch key {
        case .up: model.move(-1)
        case .down: model.move(1)
        case .submit: choose(nil)
        case .cancel: dismiss()
        default: return false
        }
        return true
    }

    private func choose(_ p: Prompt?) {
        guard let r = model.insertion(for: p) else { return }
        insert(r.text)
        if r.missing.isEmpty { dismiss() } else { notice = r.missing }
    }
}
