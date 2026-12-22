import SwiftUI
import OrreryBridge
import OrreryUI

struct FileEditPanel: View {
    let model: FilesModel
    let edit: FileEdit
    let wrap: Bool

    var body: some View {
        VStack(spacing: 0) {
            FileEditStrip(model: model, edit: edit)
            FileEditBanners(model: model, edit: edit)
            if let why = edit.draftRefusal, edit.isDirty {
                Banner(.info, title: L.s(why.key), tone: .status(.waiting)) { EmptyView() }
                    .wrappingTitle()
                    .padding(.horizontal, Space.lg)
                    .padding(.vertical, Space.xs)
            }
            CodeEditor(edit.editor, wrap: wrap, lineNumbers: true)
                .id(ObjectIdentifier(edit))
                .kitSurface(.sunken)
        }
    }
}

struct EditStateLook: Equatable {
    var icon: Icon
    var status: SessionStatus
    var key: String

    static func of(_ state: EditorState, note: EditNote?) -> EditStateLook {
        if state.saving { return EditStateLook(icon: .working, status: .working, key: "files.edit.state.saving") }
        if case .failed = note { return EditStateLook(icon: .error, status: .error, key: "files.edit.state.failed") }
        if state.dirty { return EditStateLook(icon: .edit, status: .waiting, key: "files.edit.state.dirty") }
        return EditStateLook(icon: .done, status: .done, key: "files.edit.state.saved")
    }
}

struct FileEditStrip: View {
    let model: FilesModel
    let edit: FileEdit

    var body: some View {
        let look = EditStateLook.of(edit.state, note: edit.note)
        HStack(spacing: Space.md) {
            HStack(spacing: Space.xs) {
                KitIcon(look.icon, size: .md, tone: .status(look.status))
                KitText(L.s(look.key), .small, tone: .status(look.status))
            }
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(L.s(look.key))
            Spacer(minLength: Space.md)
            KitButton(
                L.s(edit.note == .gone ? "files.edit.saveAgain" : "files.edit.save"), icon: .done, variant: .primary,
                disabled: !edit.canSave, id: "files-save"
            ) { edit.save() }
                .help(Shortcut("s", [.command]).display)
            KitButton(L.s("files.edit.done"), id: "files-done") { model.finishEdit() }
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.xs)
        .hairline(.bottom)
    }
}

struct FileEditBanners: View {
    let model: FilesModel
    let edit: FileEdit

    var body: some View {
        if edit.note != nil || edit.leave != nil {
            VStack(spacing: Space.xs) {
                note
                if edit.leave != nil { leave }
            }
            .padding(.horizontal, Space.lg)
            .padding(.vertical, Space.xs)
        }
    }

    @ViewBuilder private var note: some View {
        switch edit.note {
        case .conflict:
            if let confirm = edit.confirm {
                confirmBanner(confirm)
            } else {
                Banner(.waiting, title: L.s("files.edit.conflict"), tone: .status(.waiting)) {
                    KitButton(L.s("files.edit.conflict.reload"), icon: .refresh, id: "files-conflict-reload") { edit.askReload() }
                    KitButton(L.s("files.edit.conflict.keep"), variant: .danger, id: "files-conflict-keep") { edit.askKeep() }
                }
            }
        case .failed(let key):
            Banner(.error, title: L.s(key), tone: .status(.error)) {
                if key == SaveOutcome.deniedKey {
                    AccessButton(model: model, folder: model.accessFolder(edit.path)) { await model.allowSave() }
                }
            }
        case .gone:
            Banner(.error, title: L.s("files.edit.gone"), tone: .status(.error)) { EmptyView() }
        case nil:
            EmptyView()
        }
    }

    private func confirmBanner(_ what: EditConfirm) -> some View {
        let reload = what == .reload
        return Banner(.waiting, title: L.f(reload ? "files.edit.confirm.reload" : "files.edit.confirm.keep", edit.name), tone: .status(.waiting)) {
            KitButton(L.s("files.edit.confirm.cancel"), variant: .ghost, id: "files-confirm-cancel") { edit.cancelConfirm() }
            KitButton(L.s(reload ? "files.edit.confirm.reloadOk" : "files.edit.confirm.keepOk"), variant: .danger, id: "files-confirm-ok") { edit.acceptConfirm() }
        }
    }

    private var leave: some View {
        Banner(.waiting, title: L.s(edit.leaveBlocked ? "files.edit.leave.blocked" : "files.edit.leave"), tone: .status(.waiting)) {
            KitButton(L.s("files.edit.leave.cancel"), variant: .ghost, id: "files-leave-cancel") { edit.leaveCancel() }
            KitButton(L.s("files.edit.leave.discard"), variant: .danger, id: "files-leave-discard") { edit.leaveDiscard() }
            KitButton(L.s("files.edit.leave.save"), icon: .done, variant: .primary, id: "files-leave-save") { edit.leaveSave() }
        }
    }
}
