import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceFilesView: View {
    @Bindable var model: DeviceFilesModel
    let name: String
    let dismiss: () -> Void
    @State private var dropping = false

    var body: some View {
        ZStack {
            DialogCard(.folder, title: ToolTitle.text("devFiles.button", name), dismiss: dismiss, size: .xl, id: "device-files") {
                Segmented(scopeOptions, selection: scopeBinding, label: L.s("devtools.files.scope"), id: "device-files-scope")
                if model.scope == .app {
                    HStack(alignment: .bottom, spacing: Space.md) {
                        PkgField(text: $model.pkg, valid: model.pkg.isEmpty || model.pkgReady, id: "device-files-pkg") { Task { await model.load() } }
                        KitButton(L.s("devtools.data.load"), icon: .refresh, variant: .primary, disabled: !model.pkgReady || model.state.isLoading, id: "device-files-load") { Task { await model.load() } }
                    }
                }
                pathBar
                if let e = model.actionError { InlineNote(e, tone: .status(.error), icon: .error).kitID("status", "device-files-action-error") }
                transferArea
                listArea
                    .dropDestination(for: URL.self) { urls, _ in
                        let paths = TransferRules.dropPaths(urls)
                        guard !paths.isEmpty, model.writable, !model.working else { return false }
                        model.requestDrop(paths)
                        return true
                    } isTargeted: { dropping = $0 }
                    .overlay { if dropping { DropHint() } }
            } footer: {
                KitTextField(L.s("devtools.files.newFolder"), text: $model.newFolder, icon: .folder, id: "device-files-new-folder") { Task { await model.makeFolder() } }
                    .frame(maxWidth: DeviceToolLayout.folderField)
                KitButton(L.s("devtools.files.create"), icon: .plus, disabled: !model.folderNameValid || model.working || !model.writable, id: "device-files-create") { Task { await model.makeFolder() } }
                KitButton(L.s("devtools.files.upload"), icon: .importFile, disabled: !model.writable || model.working, id: "device-files-upload") { Task { await model.pickPush() } }
                ToolFooter(dismiss: dismiss, id: "device-files")
            }
            if let paths = model.pendingDrop, let l = model.listed {
                ConfirmCard(.importFile, title: L.s("devtools.files.push.title"), message: L.f("devtools.files.push.message", paths.count, name), preview: dropPreview(paths, l), confirmTitle: L.s("devtools.files.push.confirm"), destructive: false, confirm: { Task { await model.confirmDrop() } }, cancel: { model.pendingDrop = nil })
            }
            if case .delete(let e)? = model.pending, let l = model.listed {
                ConfirmCard(.trash, title: L.s("devtools.files.delete.title"), message: L.f(e.isDir ? "devtools.files.delete.dir" : "devtools.files.delete.file", e.name), preview: deletePreview(e, l), confirmTitle: L.s("devtools.files.delete.confirm"), confirm: { Task { await model.confirm() } }, cancel: { model.pending = nil })
            }
        }
        .task { model.listen() }
        .task { if case .idle = model.state, model.pkgReady { await model.load() } }
    }

    private func deletePreview(_ e: FsEntry, _ l: FsListed) -> [String] {
        let path = DeviceFilesModel.join(l.path, e.name)
        return l.scope == .app ? [L.f("devtools.files.delete.pkg", l.pkg), path] : [path]
    }

    private var scopeOptions: [(FsScope, String)] {
        FsScope.allCases.map { ($0, L.s("devtools.files.scope.\($0.rawValue)")) }
    }

    private var scopeBinding: Binding<FsScope> {
        Binding<FsScope>(get: { model.scope }, set: { (s: FsScope) in
            Task { @MainActor in await model.switchScope(s) }
        })
    }

    private var pathBar: some View {
        HStack(spacing: Space.md) {
            IconButton(.up, label: L.s("devtools.files.up"), id: "device-files-up") { Task { await model.up() } }
                .disabled(model.atRoot || model.state.isLoading)
            KitText(model.path, .small, tone: .secondary, lines: 1).frame(maxWidth: .infinity, alignment: .leading)
            IconButton(.refresh, label: L.s("devtools.reload"), id: "device-files-reload") { Task { await model.load() } }
                .disabled(model.state.isLoading || !model.pkgReady)
        }
        .accessibilityElement(children: .contain)
    }

    @ViewBuilder private var listArea: some View {
        switch model.state {
        case .idle:
            EmptyState(.folder, title: L.s("devtools.files.pick.title"), message: L.s("devtools.files.pick.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 2)
        case .loading:
            ToolLoading(rows: 6, id: "device-files")
        case .failed(let m):
            ToolFailure(message: m, id: "device-files") { Task { await model.load() } }
        case .ready(let l):
            if l.entries.isEmpty {
                EmptyState(.folder, title: L.s("devtools.files.empty.title"), message: L.s("devtools.files.empty.message"))
                    .frame(height: DeviceToolLayout.bodyHeight / 2)
            } else {
                entries(l)
            }
        }
    }

    private func entries(_ l: FsListing) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            ScrollView(.vertical) {
                Card(spacing: 0) {
                    ForEach(l.entries) { e in row(e) }
                }
            }
            .frame(maxHeight: DeviceToolLayout.bodyHeight)
            if l.skipped > 0 { KitText(L.f("devtools.files.skipped", l.skipped), .caption, tone: .tertiary) }
        }
        .kitID("list", "device-files-entries")
    }

    private func row(_ e: FsEntry) -> some View {
        HStack(spacing: Space.md) {
            KitIcon(e.isDir ? .folder : .file, tone: e.isDir ? .accent : .secondary)
            VStack(alignment: .leading, spacing: 0) {
                KitText(e.name, .body, lines: 1)
                if let t = e.target { KitText(L.f("devtools.files.linkTo", t), .caption, tone: .tertiary, lines: 1) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if let m = e.modified { KitText(m, .caption, tone: .tertiary) }
            KitText(e.isDir ? "" : ToolFormat.bytes(e.size), .small, tone: .tertiary).frame(width: DeviceToolLayout.sizeColumn, alignment: .trailing)
            if e.isDir { IconButton(.jump, label: L.f("devtools.files.open", e.name), size: .xs, id: "device-files-open-\(e.name)") { Task { await model.open(e) } }.disabled(model.working || model.state.isLoading) }
            if e.kind == "file" || e.isDir { IconButton(.down, label: L.f("devtools.files.pullLabel", e.name), size: .xs, id: "device-files-pull-\(e.name)") { Task { await model.pull(e) } }.disabled(!model.canPull(e)) }
            if e.kind == "file" || e.isDir { IconButton(.trash, label: L.f("devtools.files.deleteLabel", e.name), size: .xs, id: "device-files-delete-\(e.name)") { model.pending = .delete(e) }.disabled(model.working || !model.writable) }
        }
        .frame(minHeight: Size.row)
        .padding(.horizontal, Space.md)
        .accessibilityElement(children: .contain)
    }
}

extension DeviceFilesView {
    func dropPreview(_ paths: [String], _ l: FsListed) -> [String] {
        let head = [L.f("devtools.data.confirm.device", name)] + (l.scope == .app ? [L.f("devtools.files.delete.pkg", l.pkg)] : [])
        return head + [L.f("devtools.files.push.into", l.path)] + paths.prefix(6).map { ($0 as NSString).lastPathComponent } + (paths.count > 6 ? ["…"] : [])
    }

    @ViewBuilder var transferArea: some View {
        if let t = model.transfer {
            VStack(alignment: .leading, spacing: Space.xs) {
                HStack(spacing: Space.md) {
                    KitIcon(t.push ? .importFile : .down, size: .sm, tone: .accent)
                    KitText(t.push ? L.f("devtools.files.pushing", t.index + 1, t.count, t.name) : L.f("devtools.files.pulling", t.name), .small, lines: 1).frame(maxWidth: .infinity, alignment: .leading)
                    KitButton(L.s("devtools.files.cancelTransfer"), icon: .stop, id: "device-files-cancel-transfer") { Task { await model.cancelTransfer() } }
                }
                if let f = t.fraction { ProgressBar(fraction: f) } else { Shimmer(width: 200, height: Space.sm) }
            }
            .accessibilityElement(children: .contain)
            .kitID("status", "device-files-transfer")
        } else if let n = model.transferNote {
            HStack(spacing: Space.md) {
                InlineNote(n.text, tone: .status(n.error ? .error : .done), icon: n.error ? .error : .done).frame(maxWidth: .infinity, alignment: .leading)
                if !n.error, model.pulledLocal != nil {
                    KitButton(L.s("devtools.files.reveal"), icon: .folder, id: "device-files-reveal") { Task { await model.reveal() } }
                }
            }
            .kitID("status", "device-files-transfer-note")
        }
    }
}

struct DropHint: View {
    @Environment(ThemeStore.self) private var theme

    var body: some View {
        let p = theme.palette
        RoundedRectangle(cornerRadius: Radius.card)
            .strokeBorder(p.accent.color, style: StrokeStyle(lineWidth: 2, dash: [6, 4]))
            .background(RoundedRectangle(cornerRadius: Radius.card).fill(p.hover.color))
            .overlay { KitText(L.s("devtools.files.dropHint"), .bodyStrong, tone: .accent) }
            .allowsHitTesting(false)
            .accessibilityHidden(true)
    }
}
