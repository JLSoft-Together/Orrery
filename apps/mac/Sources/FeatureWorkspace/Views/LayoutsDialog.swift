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
    @State private var renaming: String?
    @State private var draft = ""
    @State private var renameFailed = false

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
                    KitButton(L.s("ws.layouts.save"), icon: .layouts, variant: .primary, disabled: trimmed.isEmpty || !canSave, id: "layouts-save", action: save)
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
            KitButton(L.s("ws.layouts.close"), variant: .secondary, key: .cancel, id: "layouts-close", action: actions.dismiss)
        }
    }

    private func save() {
        guard !trimmed.isEmpty, canSave else { return }
        actions.save(trimmed)
        name = ""
    }

    @ViewBuilder private func row(_ layout: SavedLayout) -> some View {
        if renaming == layout.name {
            HStack(spacing: Space.md) {
                InlineRenameField(L.s("ws.layouts.namePlaceholder"), text: $draft, commit: { commitRename(layout.name) }, cancel: { renaming = nil })
                if renameFailed { KitText(L.s("ws.layouts.renameTaken"), .small, tone: .status(.error)) }
            }
            .frame(height: Size.row)
        } else {
            plainRow(layout)
        }
    }

    private func commitRename(_ old: String) {
        if store.rename(from: old, to: draft) {
            renaming = nil
            renameFailed = false
        } else {
            renameFailed = true
        }
    }

    private func plainRow(_ layout: SavedLayout) -> some View {
        let isStart = store.startName == layout.name
        return ListRow(layout.name, strong: true, onTap: { actions.open(layout) }) {
            KitIcon(isStart ? .star : .layouts, size: .md, tone: isStart ? .accent : .tertiary)
        } extra: {
            Tag(L.n("ws.layouts.panes", layout.paneCount))
            if isStart { Tag(L.s("ws.layouts.onStart"), tone: .accent) }
            AgeText(date: layout.savedAt)
        } trailing: {
            IconButton(.star, label: L.s(isStart ? "ws.layouts.startOff" : "ws.layouts.startOn")) { store.setStart(isStart ? nil : layout.name) }
            IconButton(.rename, label: L.s("ws.layouts.rename")) {
                draft = layout.name
                renameFailed = false
                renaming = layout.name
            }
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
