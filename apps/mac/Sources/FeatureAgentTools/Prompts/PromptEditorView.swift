import SwiftUI
import OrreryBridge
import OrreryUI

public struct PromptEditorView: View {
    let store: PromptStore
    @State private var editing: String?
    @State private var draft = PromptDraft()
    @State private var creating = false
    @State private var error: PromptError?

    public init(store: PromptStore) {
        self.store = store
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.xl) {
            HStack(spacing: Space.md) {
                KitText(L.f("tools.prompt.count", store.items.count, PromptRules.maxItems), .small, tone: .tertiary)
                Spacer(minLength: 0)
                KitButton(L.s("tools.prompt.new"), icon: .plus, disabled: creating || editing != nil) { begin(nil) }
            }
            if let e = store.channelError { InlineNote(L.s(e.key), tone: .status(.error), icon: .toolFailed) }
            if creating || editing != nil { form }
            if store.items.isEmpty && !creating {
                EmptyState(.prompt, title: L.s("tools.prompt.empty.title"), message: L.s("tools.prompt.empty.message"))
            } else {
                LazyVStack(spacing: Space.xxs) {
                    ForEach(store.items) { p in
                        ListRow(p.title, selected: p.id == editing, strong: true, onTap: { begin(p) }) {
                            KitIcon(.prompt, size: .md, tone: .secondary)
                        } extra: {
                            KitText(PromptRules.autoTitle(p.body), .small, tone: .tertiary)
                        } trailing: {
                            if PromptRules.looksSecret(p.body) { Tag(L.s("tools.prompt.desktopOnly"), tone: .accent) }
                            if p.scope != PromptRules.scopeAll { Tag((p.scope as NSString).lastPathComponent, tone: .tertiary, mono: true) }
                            IconButton(.trash, label: L.s("tools.prompt.delete")) { Task { error = await store.delete(p.id) } }
                        }
                    }
                }
            }
        }
        .task { await store.load() }
    }

    private var form: some View {
        VStack(alignment: .leading, spacing: Space.lg) {
            FieldGroup(L.s("tools.prompt.field.title")) {
                KitTextField(L.s("tools.prompt.field.titlePh"), text: $draft.title)
            }
            FieldGroup(L.s("tools.prompt.field.body")) {
                KitTextArea(L.s("tools.prompt.field.bodyPh"), text: $draft.body, submit: save)
                KitText(L.f("tools.prompt.limit", draft.body.utf16.count, PromptRules.maxBody), .caption, tone: .tertiary)
            }
            FieldGroup(L.s("tools.prompt.field.scope")) {
                KitTextField(PromptRules.scopeAll, text: $draft.scope)
            }
            if let error { InlineNote(L.s(error.key), tone: .status(.error), icon: .toolFailed) }
            HStack(spacing: Space.md) {
                Spacer(minLength: 0)
                KitButton(L.s("action.cancel"), key: .cancel, action: cancel)
                KitButton(L.s("tools.action.save"), icon: .checkOn, variant: .primary, action: save)
            }
        }
        .padding(Space.xl)
        .elevation(.hairline, surface: .sunken, radius: Radius.card)
    }

    private func begin(_ p: Prompt?) {
        error = nil
        editing = p?.id
        creating = p == nil
        draft = p.map { PromptDraft(title: $0.title, body: $0.body, scope: $0.scope) } ?? PromptDraft()
    }

    private func cancel() {
        editing = nil
        creating = false
        error = nil
    }

    private func save() {
        let id = editing
        let d = draft
        Task {
            error = await store.save(d, id: id)
            if error == nil { cancel() }
        }
    }
}
