import SwiftUI
import OrreryBridge
import OrreryUI

public struct FilesView: View {
    @Bindable var model: FilesModel
    @AppStorage(Prefs.codeWrap) private var wrap = true
    @FocusState private var treeFocus: Bool
    private let headExtra: AnyView?

    public static let splitId = "files"
    public static let splitKey = Shortcut("b", [.command, .option])
    public static let dragPrefix = "ws.file:"

    public static func dragPayload(_ path: String, directory: Bool) -> String {
        dragPrefix + path + (directory && !path.hasSuffix("/") ? "/" : "")
    }

    public init(model: FilesModel, headExtra: AnyView? = nil) {
        self.headExtra = headExtra
        self.model = model
    }

    public var body: some View {
        ResizableSplit(id: Self.splitId, defaultWidth: Size.filesTree) {
            tree
        } detail: {
            viewer
        }
        .kitSurface(.surface)
        .overlay { RestoreConfirm(model: model) }
        .onKeyPress(phases: .down) { press in
            Self.navKey(press.characters, press.modifiers, model) || Self.editKey(press.characters, press.modifiers, model) ? .handled : .ignored
        }
        .onChange(of: model.edit.map(ObjectIdentifier.init)) { bindGoto() }
        .onAppear { bindGoto() }
        .onChange(of: model.wantsFlutter) { _, wants in
            if !wants { model.flutter?.close() }
        }
        .onDisappear { model.flutter?.close() }
        .task { await model.start() }
    }

    static func navKey(_ characters: String, _ modifiers: EventModifiers, _ model: FilesModel) -> Bool {
        if characters == "\u{F70F}" {
            Task { await model.goto(definition: !modifiers.contains(.shift)) }
            return true
        }
        guard characters.lowercased() == "f", modifiers.contains(.command), modifiers.contains(.shift) else { return false }
        Task { await model.show(.search) }
        return true
    }

    private func bindGoto() {
        model.edit?.editor.onGoto = { [weak model] definition in Task { await model?.goto(definition: definition) } }
    }

    static func editKey(_ characters: String, _ modifiers: EventModifiers, _ model: FilesModel) -> Bool {
        guard characters.lowercased() == "e", modifiers.isDisjoint(with: [.command, .control, .option, .shift]), model.canEdit else { return false }
        Task { await model.startEdit() }
        return true
    }

    static func treeKey(_ characters: String, _ modifiers: EventModifiers, _ model: FilesModel) -> Bool {
        guard model.canEditTree, model.edit == nil, model.entry.op == nil, model.entry.trash == nil, let path = model.openPath else { return false }
        let name = switch characters {
        case "\u{7F}", "\u{8}": "Backspace"
        case "\u{F728}": "Delete"
        case "\u{F709}": "F6"
        default: characters
        }
        let key = FileRules.entryKey(
            name, shift: modifiers.contains(.shift), ctrl: modifiers.contains(.control),
            meta: modifiers.contains(.command), alt: modifiers.contains(.option)
        )
        switch key {
        case .rename: model.startRename(path, directory: false)
        case .trash: model.startTrash(path, directory: false)
        case nil: return false
        }
        return true
    }

    private var tree: some View {
        VStack(spacing: 0) {
            NavTabs(model: model)
            switch model.navTab {
            case .tree: folders
            case .search, .todo: FinderPanel(model: model, finder: model.finder)
            case .outline: OutlinePanel(model: model)
            }
        }
    }

    private var folders: some View {
        VStack(spacing: 0) {
            if model.canEditTree {
                EntryToolbar(model: model)
                EntryBar(model: model)
            }
            listing
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .contentShape(Rectangle())
                .contextMenu {
                    if model.canEditTree {
                        Button(L.s("files.entry.newFile")) { model.startNew(directory: false, parent: model.root) }
                        Button(L.s("files.entry.newFolder")) { model.startNew(directory: true, parent: model.root) }
                    }
                }
                .focusable(model.canEditTree)
                .focusEffectDisabled()
                .focused($treeFocus)
                .onKeyPress(phases: .down) { press in Self.treeKey(press.characters, press.modifiers, model) ? .handled : .ignored }
        }
    }

    @ViewBuilder private var listing: some View {
        switch model.rootPhase {
        case .loading:
            ShimmerRows().padding(Space.md).frame(maxHeight: .infinity, alignment: .top)
        case .empty:
            EmptyState(.folder, title: L.s("files.empty.title"), message: model.root)
        case .failed(let f):
            EmptyState(.error, title: L.s("files.failed"), message: L.s(f.messageKey))
        case .ready:
            KitBigList(model.rows, name: "files", spacing: Space.xxs) { row in
                ListRow(
                    row.entry.name, depth: row.depth, fold: row.entry.isDirectory ? row.expanded : nil,
                    selected: model.openPath == row.entry.path, style: .files,
                    onTap: {
                        treeFocus = true
                        Task { await model.activate(row) }
                    },
                    onFold: { Task { await model.toggle(row.entry.path) } }
                ) {
                    KitIcon(row.entry.isDirectory ? .folder : .file, size: .md, tone: .tertiary)
                } trailing: {
                    if row.loading { Shimmer(width: Size.button) }
                }
                .draggable(FilesView.dragPayload(row.entry.path, directory: row.entry.isDirectory))
                .contextMenu {
                    if model.canEditTree {
                        EntryMenu(model: model, path: row.entry.path, directory: row.entry.isDirectory, depth: row.depth + 1)
                    }
                }
            }
            .padding(Space.sm)
        }
    }

    private var viewer: some View {
        VStack(spacing: 0) {
            HStack(spacing: Space.md) {
                SidebarToggle(id: Self.splitId, label: L.s("split.toggle.tree"), shortcut: Self.splitKey)
                KitIcon(.file, size: .md, tone: .secondary)
                KitText(model.openPath.map { model.tree.relative($0) } ?? L.s("files.noneOpen"), .smallStrong, truncation: .middle)
                    .help(model.openPath ?? "")
                Spacer(minLength: Space.md)
                if model.viewer == .text {
                    FilterChip(L.s("code.wrap"), icon: .wrap, selected: wrap) { wrap.toggle() }
                        .help(L.s("code.wrap.help"))
                    FindBar(
                        L.s("find.placeholder"), query: $model.query, status: model.status,
                        onKey: { model.handle($0) }, previous: { model.previous() }, next: { model.next() }
                    )
                    if model.desk != nil, model.edit == nil {
                        KitButton(L.s("files.edit.start"), icon: .edit, disabled: !model.canEdit, id: "files-edit") { Task { await model.startEdit() } }
                            .help(L.s("files.edit.tip"))
                    }
                }
                if let path = model.openPath, model.hasText, PreviewKind.of(path) != nil || model.renderKind(path) != nil || model.isFlutterSource(path) {
                    FilterChip(L.s("m8.preview.toggle"), icon: .split, selected: model.preview) { model.preview.toggle() }
                }
                if model.edit != nil {
                    IconButton(.jump, label: L.s("m8.goto.definition") + " (F12)", id: "files-goto-def") { Task { await model.goto(definition: true) } }
                    IconButton(.search, label: L.s("m8.goto.usages") + " (⇧F12)", id: "files-goto-use") { Task { await model.goto(definition: false) } }
                }
                if model.canBlame {
                    IconButton(.person, label: L.s(model.blame == nil ? "files.m2b.blame.toggle" : "files.m2b.blame.hide"), id: "files-blame") { Task { await model.toggleBlame() } }
                }
                if model.canShowHistory {
                    IconButton(.history, label: L.s("files.m2.history.open"), id: "files-history") { Task { await model.openHistory() } }
                }
                headExtra
            }
            .padding(.horizontal, Space.lg)
            .paneHeadHeight()
            .hairline(.bottom)
            if let offer = model.offer, model.viewer == .text {
                DraftOfferBanner(model: model, offer: offer)
            }
            if let history = model.history, history.path == model.openPath, model.edit == nil {
                FileHistoryPanel(model: model, state: history, wrap: wrap).frame(maxWidth: .infinity, maxHeight: .infinity)
            } else if let compare = model.offer?.compare, model.viewer == .text {
                DraftCompareView(compare: compare, wrap: wrap)
            } else if let edit = model.edit {
                gotoNotice
                previewed { FileEditPanel(model: model, edit: edit, wrap: wrap).frame(maxWidth: .infinity, maxHeight: .infinity) }
            } else {
                gotoNotice
                if let key = model.editBlock {
                    Banner(.info, title: L.s(key), tone: .status(.waiting), close: { model.dismissEditBlock() }) {
                        EmptyView()
                    } actions: {
                        if model.editDenied, let path = model.openPath {
                            AccessButton(model: model, folder: model.accessFolder(path)) { await model.allowEdit() }
                        }
                    }
                    .padding(.horizontal, Space.lg)
                    .padding(.vertical, Space.xs)
                }
                previewed {
                    content
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .focusable(model.canEdit)
                        .focusEffectDisabled()
                }
                .background { if model.viewer == .text { ReadGotoKeys(model: model) } }
            }
        }
    }

    @ViewBuilder private var gotoNotice: some View {
        if let key = model.gotoNote {
            InlineNote(L.s(key), tone: .status(.waiting), icon: .info) { model.dismissGotoNote() }
                .padding(.horizontal, Space.lg)
                .padding(.vertical, Space.xs)
        }
    }

    private func previewed<Main: View>(@ViewBuilder _ main: () -> Main) -> some View {
        HStack(spacing: 0) {
            main()
            if model.preview, let path = model.openPath, let kind = PreviewKind.of(path), model.hasText {
                DocPreviewPane(kind: kind, source: { model.textSnapshot }, stamp: model.outlineStamp, delayed: model.edit != nil)
                    .id(path)
                    .hairline(.leading)
            } else if model.preview, let path = model.openPath, let kind = model.renderKind(path), let hub = model.desk?.hub, model.hasText {
                RenderPreviewPane(model: RenderPreviewModel(root: model.root, path: path, kind: kind, hub: hub), source: { model.textSnapshot }, stamp: model.renderStamp, delayed: model.edit != nil)
                    .id(path)
                    .hairline(.leading)
            } else if model.preview, let path = model.openPath, model.isFlutterSource(path), let hub = model.desk?.hub, model.hasText {
                FlutterPreviewPane(model: model.flutterModel(hub), path: path)
                    .hairline(.leading)
            }
        }
    }

    @ViewBuilder private var content: some View {
        switch model.viewer {
        case .none:
            EmptyState(.file, title: L.s("files.pick.title"), message: L.s("files.pick.message"))
        case .loading:
            ShimmerRows().padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
        case .text:
            VStack(spacing: 0) {
                if let blame = model.blame, blame.path == model.openPath {
                    if let error = blame.error {
                        HStack(spacing: Space.sm) {
                            InlineNote(L.s(error), tone: .status(.waiting), icon: .info)
                            KitButton(L.s("action.retry"), icon: .refresh, variant: .ghost, id: "files.blame.retry") { Task { await model.loadBlame() } }
                        }
                        .padding(.horizontal, Space.lg)
                        .padding(.vertical, Space.xs)
                    }
                }
                CodeView(model.lines, style: textStyle, current: model.current?.line ?? model.focusLine, currentMark: model.current?.range ?? model.focusMark)
                    .kitSurface(.sunken)
            }
        case .binary(let size):
            if let path = model.openPath, RenderRules.isImage(path) {
                ImageFileView(path: path, root: model.root).id("\(path)|\(size)")
            } else {
                VStack(spacing: 0) {
                    EmptyState(.binary, title: L.s("files.binary"), message: Self.bytes(size))
                    ExternalOpen(model: model)
                }
            }
        case .tooLarge(let size):
            if let path = model.openPath, RenderRules.isImage(path) {
                ImageFileView(path: path, root: model.root).id("\(path)|\(size)")
            } else {
                VStack(spacing: 0) {
                    EmptyState(.binary, title: L.s("files.tooLarge"), message: L.f("files.tooLarge.message", Self.bytes(size), Self.bytes(Int64(FilesModel.readLimit))))
                    ExternalOpen(model: model)
                }
            }
        case .failed(let f):
            VStack(spacing: 0) {
                EmptyState(.error, title: Self.failedTitle(model.openPath), message: L.s(f.messageKey))
                if let path = model.openPath {
                    KitButton(L.s("action.retry"), icon: .refresh, id: "files.read.retry") { Task { await model.load(path) } }
                        .padding(.bottom, Space.x3)
                }
            }
        }
    }

    static func failedTitle(_ path: String?) -> String {
        guard let path else { return L.s("files.failed") }
        return L.f("files.failed.named", (path as NSString).lastPathComponent)
    }

    private var textStyle: CodeLineStyle {
        var style = CodeLineStyle(language: model.syntax == nil ? model.language : nil, wrap: wrap, syntax: model.syntax)
        if let blame = model.blame, blame.path == model.openPath, blame.error == nil { style.notes = blame.notes }
        return style
    }

    static func bytes(_ n: Int64) -> String {
        ByteCountFormatter.string(fromByteCount: n, countStyle: .file)
    }
}

struct ReadGotoKeys: View {
    let model: FilesModel

    var body: some View {
        ZStack {
            key(definition: true, modifiers: [])
            key(definition: false, modifiers: .shift)
        }
        .frame(width: 0, height: 0)
        .opacity(0)
        .accessibilityHidden(true)
    }

    private func key(definition: Bool, modifiers: EventModifiers) -> some View {
        Button(L.s(definition ? "m8.goto.definition" : "m8.goto.usages")) { Task { await model.goto(definition: definition) } }
            .keyboardShortcut(KeyEquivalent("\u{F70F}"), modifiers: modifiers)
    }
}

struct ExternalOpen: View {
    let model: FilesModel

    var body: some View {
        if model.canOpenExternal {
            VStack(spacing: Space.sm) {
                KitButton(L.s("files.external"), icon: .jump, id: "files-external") { Task { await model.openExternal() } }
                if let key = model.externalNote { InlineNote(L.s(key), tone: .status(.error), icon: .error) }
            }
            .padding(Space.xl)
        }
    }
}
