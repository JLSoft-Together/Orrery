import SwiftUI
import OrreryUI

public struct LayoutsActions {
    public var save: (String) -> Void
    public var open: (SavedLayout) -> Void
    public var delete: (String) -> Void
    public var dismiss: () -> Void

    public init(
        save: @escaping (String) -> Void, open: @escaping (SavedLayout) -> Void,
        delete: @escaping (String) -> Void, dismiss: @escaping () -> Void
    ) {
        self.save = save
        self.open = open
        self.delete = delete
        self.dismiss = dismiss
    }
}

public struct LayoutsDialog: View {
    let store: LayoutStore
    let canSave: Bool
    let actions: LayoutsActions
    @State private var name = ""
    @State private var confirming: String?

    public init(store: LayoutStore, canSave: Bool, actions: LayoutsActions) {
        self.store = store
        self.canSave = canSave
        self.actions = actions
    }

    private var trimmed: String { name.trimmingCharacters(in: .whitespacesAndNewlines) }

    public var body: some View {
        DialogCard(.layouts, title: L.s("ws.layouts.title"), dismiss: actions.dismiss) {
            FieldGroup(L.s("ws.layouts.saveCurrent")) {
                HStack(spacing: Space.md) {
                    KitTextField(L.s("ws.layouts.namePlaceholder"), text: $name, autoFocus: true) { key in
                        switch key {
                        case .submit: save()
                        case .cancel: actions.dismiss()
                        default: return false
                        }
                        return true
                    }
                    KitButton(L.s("ws.layouts.save"), icon: .layouts, variant: .primary, disabled: trimmed.isEmpty || !canSave, action: save)
                }
            }
            FieldGroup(L.s("ws.layouts.saved")) {
                if store.layouts.isEmpty {
                    InlineNote(L.s("ws.layouts.none"))
                } else {
                    ScrollView {
                        LazyVStack(alignment: .leading, spacing: Space.xxs) {
                            ForEach(store.layouts, id: \.name) { layout in row(layout) }
                        }
                    }
                    .frame(maxHeight: Size.paletteList)
                }
            }
        } footer: {
            Spacer()
            KitButton(L.s("ws.layouts.close"), variant: .secondary, key: .cancel, action: actions.dismiss)
        }
    }

    private func save() {
        guard !trimmed.isEmpty, canSave else { return }
        actions.save(trimmed)
        name = ""
    }

    private func row(_ layout: SavedLayout) -> some View {
        ListRow(layout.name, strong: true, onTap: { actions.open(layout) }) {
            KitIcon(.layouts, size: .md, tone: .tertiary)
        } extra: {
            Tag(L.f("ws.layouts.panes", layout.paneCount))
            AgeText(date: layout.savedAt)
        } trailing: {
            KitButton(L.s("ws.layouts.open"), variant: .secondary) { actions.open(layout) }
            if confirming == layout.name {
                KitButton(L.s("ws.layouts.confirmDelete"), variant: .danger) {
                    confirming = nil
                    actions.delete(layout.name)
                }
            } else {
                IconButton(.close, label: L.s("ws.layouts.delete")) { confirming = layout.name }
            }
        }
    }
}
