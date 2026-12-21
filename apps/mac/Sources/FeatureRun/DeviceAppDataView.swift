import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceAppDataView: View {
    @Bindable var model: DeviceAppDataModel
    let name: String
    let dismiss: () -> Void

    var body: some View {
        ZStack {
            DialogCard(.data, title: ToolTitle.text("appData.button", name), dismiss: dismiss, size: .xl, id: "device-app-data") {
                HStack(alignment: .bottom, spacing: Space.md) {
                    PkgField(text: $model.pkg, valid: model.pkg.isEmpty || model.pkgReady, id: "device-app-data-pkg") { Task { await model.load() } }
                    KitButton(L.s("devtools.data.load"), icon: .refresh, variant: .primary, disabled: !model.pkgReady || model.state.isLoading, id: "device-app-data-load") { Task { await model.load() } }
                }
                KitText(L.s("devtools.data.writeHint"), .caption, tone: .tertiary, lines: 2)
                KitText(L.s("devtools.data.exportHint"), .caption, tone: .tertiary, lines: 2)
                if let n = model.actionNote { InlineNote(n.text, tone: .status(n.error ? .error : .done), icon: n.error ? .error : .done).kitID("status", "device-app-data-note") }
                if let kind = model.backup.running { backupRunning(kind) }
                if model.backup.retry != nil, model.actionNote?.error == true, !model.working {
                    KitButton(L.s("devtools.data.retry"), icon: .refresh, id: "device-app-data-retry") { Task { await model.retryBackup() } }
                }
                listArea
            } footer: {
                KitButton(L.s("devtools.data.clear"), icon: .trash, variant: .danger, disabled: model.listedPkg == nil || model.working, id: "device-app-data-clear") { model.pendingClear = true }
                KitButton(L.s("devtools.data.export"), icon: .exportFile, disabled: model.listedPkg == nil || model.working, id: "device-app-data-export") { Task { await model.runExport() } }
                KitButton(L.s("devtools.data.import"), icon: .importFile, disabled: model.listedPkg == nil || model.working, id: "device-app-data-import") { model.requestImport() }
                ToolFooter(dismiss: dismiss, id: "device-app-data")
            }
            confirms
        }
    }

    @ViewBuilder private var confirms: some View {
        if model.pendingClear, let pkg = model.listedPkg {
            ConfirmCard(.trash, title: L.s("devtools.data.clear.title"), message: L.f("devtools.data.clear.message", pkg, name), preview: [L.f("devtools.data.confirm.device", name), L.f("devtools.data.confirm.pkg", pkg)], confirmTitle: L.s("devtools.data.clear.confirm"), confirm: { Task { await model.confirmClear() } }, cancel: { model.pendingClear = false })
        } else if model.backup.pendingImport, let pkg = model.listedPkg {
            ConfirmCard(.importFile, title: L.s("devtools.data.import.title"), message: L.f("devtools.data.import.message", pkg, name), preview: [L.f("devtools.data.confirm.device", name), L.f("devtools.data.confirm.pkg", pkg), L.s("devtools.data.confirm.overwrite")], confirmTitle: L.s("devtools.data.import.confirm"), confirm: { Task { await model.confirmImport(device: name) } }, cancel: { model.dismissImport() })
        } else if model.edit.pendingWrite, let pkg = model.listedPkg, let key = model.edit.key, let file = model.openName {
            ConfirmCard(.edit, title: L.s("devtools.data.prefs.writeTitle"), message: L.f("devtools.data.prefs.writeMessage", pkg, name), preview: [L.f("devtools.data.confirm.device", name), L.f("devtools.data.confirm.pkg", pkg), L.f("devtools.data.confirm.file", file), L.f("devtools.data.confirm.key", key), L.f("devtools.data.confirm.change", PrefShown.text(model.edit.before), PrefShown.text(model.editAfter ?? .null))], confirmTitle: L.s("devtools.data.prefs.writeConfirm"), confirm: { Task { await model.confirmWrite() } }, cancel: { model.dismissConfirm() })
        } else if model.edit.pendingRestore, let pkg = model.listedPkg, let file = model.openName {
            ConfirmCard(.undo, title: L.s("devtools.data.prefs.restoreTitle"), message: L.f("devtools.data.prefs.restoreMessage", pkg, name), preview: [L.f("devtools.data.confirm.device", name), L.f("devtools.data.confirm.pkg", pkg), L.f("devtools.data.confirm.file", file)], confirmTitle: L.s("devtools.data.prefs.restoreConfirm"), confirm: { Task { await model.confirmRestore() } }, cancel: { model.dismissConfirm() })
        }
    }

    @ViewBuilder private func backupRunning(_ kind: BackupKind) -> some View {
        let text = L.s(kind == .export ? "devtools.data.export.running" : "devtools.data.import.running")
        HStack(spacing: Space.sm) {
            Spinner(label: text)
            KitText(text, .small, tone: .secondary)
            Text(model.backup.started, style: .timer).kitFont(.small)
        }
        .kitID("status", "device-app-data-backup")
    }

    @ViewBuilder private var listArea: some View {
        switch model.state {
        case .idle:
            EmptyState(.data, title: L.s("devtools.data.pick.title"), message: L.s("devtools.data.pick.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 2)
        case .loading:
            ToolLoading(rows: 5, id: "device-app-data")
        case .failed(let m):
            ToolFailure(message: m, id: "device-app-data") { Task { await model.load() } }
        case .ready(let l):
            if model.openName != nil { detail } else { listing(l) }
        }
    }

    @ViewBuilder private func listing(_ l: AppDataListing) -> some View {
        if l.databases.isEmpty && l.prefs.isEmpty {
            EmptyState(.data, title: L.s("devtools.data.empty.title"), message: L.s("devtools.data.empty.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 2)
        } else {
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: Space.lg) {
                    section(L.s("devtools.data.databases"), l.databases) { f in Task { await model.openDb(f.name) } }
                    section(L.s("devtools.data.prefs"), l.prefs) { f in Task { await model.openPrefs(f.name) } }
                    if l.skipped > 0 { KitText(L.f("devtools.data.skipped", l.skipped), .caption, tone: .tertiary) }
                }
            }
            .frame(maxHeight: DeviceToolLayout.bodyHeight)
        }
    }

    @ViewBuilder private func section(_ title: String, _ files: [AppDataFile], open: @escaping (AppDataFile) -> Void) -> some View {
        if !files.isEmpty {
            VStack(alignment: .leading, spacing: Space.xs) {
                KitText(title, .bodyStrong)
                Card(spacing: 0) {
                    ForEach(files) { f in
                        HStack(spacing: Space.md) {
                            KitIcon(.file, tone: .secondary)
                            KitText(f.name, .body).frame(maxWidth: .infinity, alignment: .leading)
                            if f.wal { Chip(L.s("devtools.data.wal"), tone: .secondary) }
                            KitText(ToolFormat.bytes(f.size), .small, tone: .tertiary)
                            KitButton(L.s("devtools.data.open"), icon: .read, id: "device-app-data-open-\(f.name)") { open(f) }
                        }
                        .frame(minHeight: Size.row)
                        .padding(.horizontal, Space.md)
                        .accessibilityElement(children: .contain)
                    }
                }
            }
        }
    }

    @ViewBuilder private var detail: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            ToolHeaderRow(model.openName ?? "") {
                KitButton(L.s("devtools.data.back"), icon: .up, id: "device-app-data-back") { Task { await model.closeDetail() } }
            }
            switch model.detail {
            case .idle, .loading:
                ToolLoading(rows: 5, id: "device-app-data-detail")
            case .failed(let m):
                ToolFailure(message: m, id: "device-app-data-detail") { Task { await model.reopen() } }
            case .ready(let d):
                switch d.kind {
                case .prefs(let entries, let hasOriginal): DeviceAppPrefsView(model: model, entries: entries, hasOriginal: hasOriginal)
                case .db(_, let tables, let frames): DeviceAppDbView(model: model, tables: tables, frames: frames)
                }
            }
        }
    }
}

enum PrefShown {
    static func text(_ v: JSONValue) -> String {
        if let a = v.array { return "[" + a.compactMap(\.string).joined(separator: ", ") + "]" }
        return v.string ?? ""
    }
}
