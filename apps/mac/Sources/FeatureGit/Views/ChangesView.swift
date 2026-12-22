import SwiftUI
import OrreryBridge
import OrreryUI

public struct ChangesContext {
    public var review: (() -> Void)?
    public var openLog: (() -> Void)?
    public var targets: () -> [CommentTarget]
    public var input: any PaneInput

    public init(review: (() -> Void)?, openLog: (() -> Void)? = nil, targets: @escaping () -> [CommentTarget] = { [] }, input: any PaneInput = LoggingPaneInput()) {
        self.review = review
        self.openLog = openLog
        self.targets = targets
        self.input = input
    }
}

public struct ChangesView: View {
    @Bindable var model: ChangesModel
    let context: ChangesContext
    @AppStorage(Prefs.codeWrap) private var wrap = true

    public static let splitId = "changes"
    public static let splitKey = Shortcut("b", [.command, .option])

    public init(model: ChangesModel, context: ChangesContext) {
        self.model = model
        self.context = context
    }

    public var body: some View {
        VStack(spacing: 0) {
            toolbar
            if let note = model.note {
                InlineNote(note.text, tone: note.error ? .status(.error) : .secondary, icon: note.error ? .error : .done) { model.note = nil }
                    .hairline(.bottom)
            }
            content.frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .kitSurface(.surface)
        .overlay { confirm }
        .overlay { StashDialog(model: model) }
        .overlay { StashListDialog(model: model) }
        .overlay { CheckpointDialog(changes: model) }
        .onAppear { model.setVisible(true) }
        .onDisappear { model.setVisible(false) }
    }

    private var toolbar: some View {
        HStack(spacing: Space.md) {
            SidebarToggle(id: Self.splitId, label: L.s("split.toggle.files"), shortcut: Self.splitKey)
            KitIcon(.diff, size: .md, tone: .secondary)
            KitText(L.f("changes.count", model.files.count), .smallStrong)
            if model.added + model.removed > 0 {
                KitText("+" + String(model.added), .monoSmall, tone: .status(.done))
                KitText("-" + String(model.removed), .monoSmall, tone: .status(.error))
            }
            if let branch = model.currentBranch {
                KitMenuButton(branch, icon: .branch, variant: .ghost, disabled: model.busy, entries: model.branches.filter { !$0.current }.map { b in
                    MenuEntry(id: b.name, title: b.name, icon: .branch) { Task { await model.requestSwitch(b.name) } }
                })
                .help(L.s("git.branch.switch"))
            }
            KitText(model.repo, .small, tone: .tertiary, truncation: .middle)
            Spacer(minLength: Space.md)
            FilterChip(L.s("code.wrap"), icon: .wrap, selected: wrap) { wrap.toggle() }
                .help(L.s("code.wrap.help"))
            IconButton(.refresh, label: L.s("changes.refresh")) { Task { await model.load() } }
            if let openLog = context.openLog {
                KitButton(L.s("changes.openLog"), icon: .branch, variant: .ghost, action: openLog)
                    .help(L.s("changes.openLog.help"))
            }
            KitButton(L.s("git.stash"), icon: .fixture, variant: .ghost, disabled: !model.canStash) { model.requestStash() }
                .help(L.s("git.stash.help"))
            if model.hasStashPanel {
                KitButton(L.s("git.m2.stash.open"), variant: .ghost, id: "changes.stashes") { Task { await model.openStashes() } }
            }
            if model.hasCheckpoints {
                IconButton(.history, label: L.s("git.m2b.cp.open"), id: "changes.checkpoints") { Task { await model.openCheckpoints() } }
                    .help(L.s("git.m2b.cp.open"))
            }
            if let review = context.review {
                KitButton(L.s("changes.review"), icon: .codex, disabled: model.files.isEmpty, action: review)
                    .help(L.s("changes.review.help"))
            }
        }
        .padding(.horizontal, Space.lg)
        .paneHeadHeight()
        .hairline(.bottom)
    }

    @ViewBuilder private var content: some View {
        switch model.phase {
        case .loading:
            ShimmerRows().padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
        case .empty:
            VStack(spacing: 0) {
                EmptyState(.done, title: L.s("changes.empty.title"), message: L.s("changes.empty.message"))
                    .frame(maxHeight: .infinity)
                if model.canAmend { CommitBox(model: model) }
            }
        case .failed(let f):
            EmptyState(.error, title: L.s("changes.failed"), message: L.s(f.messageKey)) {
                KitButton(L.s("action.retry"), icon: .refresh) { Task { await model.load() } }
            }
        case .ready:
            ResizableSplit(id: Self.splitId) {
                ChangesFileList(model: model)
            } detail: {
                ChangesDiffPane(model: model, context: context, wrap: wrap)
            }
        }
    }

    @ViewBuilder private var confirm: some View {
        switch model.confirm {
        case .discardFile(let f):
            ConfirmCard(
                .discard, title: L.s("git.discard.file.title"), message: L.f("git.discard.file.message", f.path),
                confirmTitle: L.s("git.discard.confirm"),
                confirm: { Task { await model.confirmPending() } }, cancel: { model.cancelPending() }
            )
        case .discardHunk(let path, _, let preview):
            ConfirmCard(
                .discard, title: L.s("git.discard.hunk.title"), message: L.f("git.discard.hunk.message", path), preview: preview,
                confirmTitle: L.s("git.discard.confirm"),
                confirm: { Task { await model.confirmPending() } }, cancel: { model.cancelPending() }
            )
        case .revertBlock(let path, _, let preview):
            ConfirmCard(
                .discard, title: L.s("diff.revert.title"), message: L.f("diff.revert.message", path), preview: preview,
                confirmTitle: L.s("git.discard.confirm"),
                confirm: { Task { await model.confirmPending() } }, cancel: { model.cancelPending() }
            )
        case .switchBranch(let name):
            ConfirmCard(
                .branch, title: L.s("git.switch.title"), message: L.f("git.switch.message", name, model.files.count),
                confirmTitle: L.s("git.switch.confirm"), destructive: false,
                confirm: { Task { await model.confirmPending() } }, cancel: { model.cancelPending() }
            )
        case .discardAll(let plan):
            ConfirmCard(
                .discard, title: L.s(plan.staged ? "git.m2.discardStaged.title" : "git.m2.discardAll.title"),
                message: L.f(plan.staged ? "git.m2.discardStaged.message" : "git.m2.discardAll.message", plan.changes.count, plan.trashed),
                preview: plan.preview, confirmTitle: L.s("git.discard.confirm"),
                confirm: { Task { await model.confirmPending() } }, cancel: { model.cancelPending() }
            )
        case nil:
            EmptyView()
        }
    }
}
