import SwiftUI
import OrreryUI

struct NotesPanel: View {
    @Environment(ThemeStore.self) private var theme
    @Bindable var model: ProjectNotesModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            ToolHint(L.s("m9.notes.hint"))
            if let f = model.fail { ToolFailure(fail: f) { Task { await model.refresh() } } }
            if model.conflict { conflict }
            if model.tooLarge { InlineNote(L.s("m9.err.too-large"), tone: .status(.error), icon: .toolFailed) }
            if model.loaded {
                editor
                HStack(spacing: Space.md) {
                    KitText(status, .small, tone: model.dirty ? .accent : .tertiary)
                    Spacer(minLength: 0)
                    KitButton(L.s("m9.notes.reload"), icon: .refresh, disabled: model.saving) { model.askReload() }
                    KitButton(L.s("m9.notes.save"), icon: .check, variant: .primary, shortcut: Shortcut("s", .command), disabled: !model.canSave) { Task { await model.save() } }
                }
                .background { KeyAction(Shortcut("s", .command)) { Task { await model.save() } } }
            } else if model.fail == nil {
                ShimmerRows(count: 8)
                Spacer(minLength: 0)
            }
        }
        .padding(.horizontal, Space.x3)
        .padding(.vertical, Space.lg)
    }

    private var status: String {
        if model.saving { return L.s("m9.notes.saving") }
        return L.s(model.dirty ? "m9.notes.unsaved" : "m9.notes.saved")
    }

    private var conflict: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            InlineNote(L.s("m9.notes.conflict"), tone: .status(.waiting), icon: .info)
            ToolHeading(L.s("m9.notes.onDisk"))
            ScrollView(.vertical) { ToolMono(text: model.disk.isEmpty ? L.s("m9.notes.diskEmpty") : model.disk) }
                .frame(maxHeight: Space.x4 * 5)
            HStack(spacing: Space.md) {
                Spacer(minLength: 0)
                KitButton(L.s("m9.notes.takeDisk")) { model.askReload() }
                KitButton(L.s("m9.notes.overwrite"), variant: .danger, disabled: model.saving || model.tooLarge) { model.askOverwrite() }
            }
        }
    }

    private var editor: some View {
        let p = theme.palette
        return TextEditor(text: $model.draft)
            .kitFont(.body)
            .foregroundStyle(p.ink.color)
            .scrollContentBackground(.hidden)
            .padding(Space.sm)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(p.sunken.color, in: KitShape.control)
            .overlay(KitShape.control.strokeBorder(p.line2.color))
            .accessibilityLabel(L.s("m9.tab.notes"))
    }
}
