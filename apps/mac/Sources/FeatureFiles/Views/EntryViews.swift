import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

struct EntryToolbar: View {
    let model: FilesModel

    var body: some View {
        HStack(spacing: Space.xs) {
            Spacer(minLength: 0)
            IconButton(.plus, label: L.s("files.entry.newFile"), id: "files-new-file") { model.startNew(directory: false) }
                .help(L.s("files.entry.newFile"))
            IconButton(.folder, label: L.s("files.entry.newFolder"), id: "files-new-dir") { model.startNew(directory: true) }
                .help(L.s("files.entry.newFolder"))
        }
        .padding(.horizontal, Space.md)
        .paneHeadHeight()
        .hairline(.bottom)
    }
}

struct EntryMenu: View {
    let model: FilesModel
    let path: String
    let directory: Bool
    let depth: Int

    var body: some View {
        let parent = directory ? path : (path as NSString).deletingLastPathComponent
        ForEach(FileRules.entryMenu(path: path, name: (path as NSString).lastPathComponent, depth: depth, directory: directory)) { item in
            switch item.id {
            case "new-file": Button(L.s("files.entry.newFile")) { model.startNew(directory: false, parent: parent) }
            case "new-folder": Button(L.s("files.entry.newFolder")) { model.startNew(directory: true, parent: parent) }
            case "rename":
                Button(title("files.entry.rename", item)) { model.startRename(path, directory: directory) }.disabled(item.disabled)
            default:
                Button(title("files.entry.trash", item), role: .destructive) { model.startTrash(path, directory: directory) }.disabled(item.disabled)
            }
        }
        Divider()
        Button(L.s("files.entry.reveal")) { NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)]) }
    }

    private func title(_ key: String, _ item: EntryMenuItem) -> String {
        [L.s(key), item.shortcut].compactMap { $0 }.joined(separator: "  ")
    }
}

struct AccessButton: View {
    let model: FilesModel
    let folder: String
    let run: () async -> Void

    var body: some View {
        if model.access == .refused {
            KitText(L.s("files.access.refused"), .small, tone: .status(.error))
        }
        KitButton(L.f("files.access.allow", folder), icon: .shield, variant: .primary, disabled: model.access == .asking, id: "files-allow") {
            Task { await run() }
        }
    }
}

struct EntryBar: View {
    let model: FilesModel

    var body: some View {
        if let ask = model.entry.trash {
            bar {
                KitText(L.f(ask.directory ? "files.entry.trashAskDir" : "files.entry.trashAsk", ask.name), .small, lines: nil)
                    .fixedSize(horizontal: false, vertical: true)
                error
                HStack(spacing: Space.md) {
                    Spacer(minLength: 0)
                    KitButton(L.s("files.entry.cancel"), id: "files-trash-cancel") { model.cancelEntry() }
                    KitButton(L.s("files.entry.trashOk"), icon: .trash, variant: .danger, disabled: model.entry.busy || model.entry.locked, id: "files-trash-ok") {
                        Task { await model.confirmTrash() }
                    }
                }
                allow((ask.path as NSString).deletingLastPathComponent)
            }
        } else if let op = model.entry.op {
            bar {
                KitText(title(op), .small, tone: .tertiary, truncation: .middle)
                KitTextField(L.s("files.entry.name"), text: Binding(get: { model.entry.name }, set: { model.typeEntry($0) }), autoFocus: true, id: "files-entry-name") { key in
                    switch key {
                    case .submit: Task { await model.commitEntry() }
                    case .cancel: model.cancelEntry()
                    default: return false
                    }
                    return true
                }
                .id(model.entryToken)
                error
                HStack(spacing: Space.md) {
                    Spacer(minLength: 0)
                    KitButton(L.s("files.entry.cancel"), id: "files-entry-cancel") { model.cancelEntry() }
                    KitButton(L.s(okKey(op)), variant: .primary, disabled: model.entry.busy || model.entry.locked, id: "files-entry-ok") {
                        Task { await model.commitEntry() }
                    }
                }
                allow(folder(op))
            }
        }
    }

    private func bar<C: View>(@ViewBuilder _ content: () -> C) -> some View {
        VStack(alignment: .leading, spacing: Space.xs, content: content)
            .padding(.horizontal, Space.md)
            .padding(.vertical, Space.xs)
            .hairline(.bottom)
    }

    @ViewBuilder private var error: some View {
        if let key = model.entry.error {
            HStack(alignment: .firstTextBaseline, spacing: Space.xs) {
                KitIcon(.error, size: .sm, tone: .status(.error))
                KitText(L.s(key), .small, tone: .status(.error), lines: nil).fixedSize(horizontal: false, vertical: true)
            }
            .accessibilityElement(children: .combine)
        }
    }

    @ViewBuilder private func allow(_ folder: String) -> some View {
        if model.entry.denied {
            AccessButton(model: model, folder: (folder as NSString).lastPathComponent) { await model.allowEntry() }
        }
    }

    private func folder(_ op: EntryOp) -> String {
        switch op {
        case .new(let parent, _): parent
        case .rename(let path, _): (path as NSString).deletingLastPathComponent
        }
    }

    private func okKey(_ op: EntryOp) -> String {
        if case .new = op { return "files.entry.create" }
        return "files.entry.renameOk"
    }

    private func title(_ op: EntryOp) -> String {
        switch op {
        case .new(let parent, _):
            L.f("files.entry.createIn", parent == model.root ? (model.root as NSString).lastPathComponent : model.tree.relative(parent))
        case .rename(let path, _):
            L.f("files.entry.renameFrom", (path as NSString).lastPathComponent)
        }
    }
}
