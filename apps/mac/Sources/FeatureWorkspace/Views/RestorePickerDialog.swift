import SwiftUI
import OrreryUI

public struct RestorePickerActions {
    public var restore: (SavedLayout) -> Void
    public var dismiss: () -> Void

    public init(restore: @escaping (SavedLayout) -> Void, dismiss: @escaping () -> Void) {
        self.restore = restore
        self.dismiss = dismiss
    }
}

public struct RestorePickerDialog: View {
    let model: RestorePickerModel
    let actions: RestorePickerActions

    public init(model: RestorePickerModel, actions: RestorePickerActions) {
        self.model = model
        self.actions = actions
    }

    public var body: some View {
        let picker = model.picker
        DialogCard(.history, title: L.s("restore.title"), dismiss: actions.dismiss, size: .lg, id: "restore-picker") {
            KitText(L.s("restore.body"), .small, tone: .secondary)
            if model.unclean { InlineNote(L.s("restore.unclean"), tone: .status(.waiting), icon: .error) }
            ScrollView {
                LazyVStack(alignment: .leading, spacing: Space.xxs) {
                    ForEach(picker.projects) { project in row(project, picker) }
                }
            }
            .frame(maxHeight: Size.paletteList)
        } footer: {
            if picker.pickable {
                KitButton(L.s("restore.all"), variant: .ghost, action: model.toggleAll)
            }
            Spacer()
            KitButton(L.s("restore.skip"), variant: .secondary, key: .cancel, action: actions.dismiss)
            KitButton(primaryTitle(picker), icon: .history, variant: .primary, key: .confirm) { actions.restore(model.result) }
        }
    }

    private func primaryTitle(_ picker: RestorePicker) -> String {
        picker.runCount > 0 ? L.f("restore.run", picker.runCount) : L.s("restore.layoutOnly")
    }

    private func row(_ project: RestoreProject, _ picker: RestorePicker) -> some View {
        let gone = picker.isGone(project.key)
        let picked = picker.isPicked(project.key)
        return ListRow(project.name, selected: picker.pickable && picked, strong: true, onTap: { model.toggle(project.key) }) {
            if picker.pickable {
                KitIcon(picked ? .checkOn : .checkOff, size: .lg, tone: picked ? .accent : .tertiary)
            } else {
                KitIcon(.folder, size: .md, tone: .tertiary)
            }
        } extra: {
            if gone { Tag(L.s("restore.gone"), tone: .status(.waiting)) }
            Tag(L.f("restore.tabs", project.tabs))
        } trailing: {
        }
        .disabled(gone)
    }
}
