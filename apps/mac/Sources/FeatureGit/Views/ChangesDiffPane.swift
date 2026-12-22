import SwiftUI
import OrreryBridge
import OrreryUI

struct ChangesDiffPane: View {
    @Bindable var model: ChangesModel
    let context: ChangesContext
    let wrap: Bool

    var body: some View {
        VStack(spacing: 0) {
            if let f = model.selectedChange { header(f) }
            DiffNotesList(model: model.comments) { path in Task { await model.select(path) } }
            diff.frame(maxWidth: .infinity, maxHeight: .infinity)
            CommentBar(model: model.comments, targets: context.targets(), input: context.input)
        }
        .background { DiffStepShortcuts(model: model) }
    }

    private func header(_ f: GitFileChange) -> some View {
        HStack(spacing: Space.sm) {
            KitText(f.path, .small, tone: .secondary, truncation: .middle).help(f.path)
            Spacer(minLength: Space.sm)
            if model.blockCount > 0 {
                KitText(L.f("diff.change.position", model.currentBlock + 1, model.blockCount), .caption, tone: .tertiary)
                IconButton(.chevronUp, label: L.s("diff.change.prev"), size: .sm, id: "diff.prev") { model.stepBlock(-1) }
                IconButton(.chevronDown, label: L.s("diff.change.next"), size: .sm, id: "diff.next") { model.stepBlock(1) }
            }
            DiffOptionsButton(model: model)
            Segmented(DiffLayoutMode.allCases.map { ($0, L.s("diff.layout.\($0.rawValue)")) }, selection: Binding(
                get: { model.layout }, set: { l in model.pickLayout(l) }
            ))
            if model.comments.selection == nil {
                KitText(L.s("comments.hint"), .caption, tone: .tertiary)
            }
            if f.stageState == .partial {
                Segmented(GitDiffSide.allCases.map { ($0, L.s("git.side.\($0.rawValue)")) }, selection: Binding(
                    get: { model.side }, set: { s in model.pick(s) }
                ))
            }
            if f.unstaged {
                KitButton(L.s("git.discard"), icon: .discard, variant: .ghost, disabled: model.busy) { model.requestDiscard(f.path) }
            }
        }
        .padding(.horizontal, Space.lg)
        .paneHeadHeight()
        .hairline(.bottom)
    }

    @ViewBuilder private var diff: some View {
        if let picture = model.picture, picture.path == model.selected {
            PictureDiffView(picture: picture)
        } else if model.rows.isEmpty {
            if model.diffLoading {
                ShimmerRows().padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
            } else {
                EmptyState(.file, title: L.s("changes.noDiff.title"), message: L.s("changes.noDiff.message"))
            }
        } else if model.layout == .split {
            VStack(spacing: 0) {
                splitView.kitSurface(.sunken)
                splitComments
            }
        } else {
            DiffView(
                model.items, style: CodeLineStyle(language: model.language, wrap: wrap, twoGutters: true),
                current: model.blockCount > 0 ? model.currentBlock : nil,
                canRevert: model.canRevertBlocks, revertBlocked: model.revertBlocked,
                selection: model.comments.selection,
                onSelect: { id, extend in model.comments.select(id, extend: extend) },
                onExpand: { key in Task { await model.expand(key) } },
                onRevert: { block in model.requestRevert(block: block) },
                onFocus: { block in model.focusBlock(block) },
                below: { row in below(row.line) },
                gap: { hunk in if model.canApplyHunks { hunkActions(hunk) } }
            )
            .kitSurface(.sunken)
        }
    }

    private var splitView: some View {
        SplitDiffView(
            model.split, current: model.blockCount > 0 ? model.currentBlock : nil,
            canRevert: model.canRevertBlocks, revertBlocked: model.revertBlocked,
            sides: (L.s("diff.split.before"), L.s("diff.split.after")),
            popup: Bindable(model).popupBlock,
            onExpand: { key in Task { await model.expand(key) } },
            onRevert: { block in model.requestRevert(block: block) },
            onFocus: { block in model.focusBlock(block) },
            isSelected: { row, pane in model.splitSelected(row, pane) },
            onSelect: { row, pane, extend in model.selectSplit(row, pane, extend: extend) }
        ) { block in
            if let info = model.popupInfo(block) {
                HunkPopup(
                    info: info, rollbackBlocked: model.revertBlocked, canRollback: model.canRevertBlocks,
                    onStep: { d in
                        let next = HunkPopupText.step(block, delta: d, total: info.total)
                        model.focusBlock(next)
                        model.popupBlock = next
                    },
                    onRollback: { model.popupBlock = nil; model.requestRevert(block: block) },
                    onClose: { model.popupBlock = nil }
                )
            }
        }
    }

    @ViewBuilder private func below(_ line: CodeLine) -> some View {
        if model.comments.selection?.upperBound == line.id {
            draft
        }
        let here = anchored(line)
        if !here.isEmpty {
            VStack(alignment: .leading, spacing: Space.xs) {
                ForEach(here) { c in CommentCard(comment: c) { model.comments.remove(c.id) } }
            }
            .padding(.horizontal, Space.x4)
            .padding(.vertical, Space.xs)
        }
    }

    private func anchored(_ line: CodeLine) -> [DiffComment] {
        guard let path = model.selected, line.tone != .meta, line.tone != .hunk, let n = Int(line.gutter2 ?? "") ?? Int(line.gutter) else { return [] }
        return model.comments.comments(for: path).filter { $0.endLine == n }
    }

    private func hunkActions(_ hunk: Int) -> some View {
        HStack(spacing: Space.sm) {
            if model.side == .unstaged {
                KitButton(L.s("git.stage.hunk"), icon: .stage, variant: .ghost, disabled: model.busy) { Task { await model.hunkAction(hunk, .stage) } }
                KitButton(L.s("git.discard.hunk"), icon: .discard, variant: .ghost, disabled: model.busy) { Task { await model.hunkAction(hunk, .discard) } }
            } else {
                KitButton(L.s("git.unstage.hunk"), icon: .unstage, variant: .ghost, disabled: model.busy) { Task { await model.hunkAction(hunk, .unstage) } }
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.x4)
        .padding(.vertical, Space.xxs)
    }

    var draft: some View {
        HStack(spacing: Space.sm) {
            KitIcon(.comment, size: .sm, tone: .accent)
            KitTextField(L.s("comments.placeholder"), text: Bindable(model.comments).draft, autoFocus: true) { key in
                switch key {
                case .submit: save()
                case .cancel: model.comments.clearSelection()
                default: return false
                }
                return true
            }
            .frame(width: Size.commentField)
            KitButton(L.s("comments.save"), variant: .primary, disabled: model.comments.draft.isEmpty) { save() }
            KitButton(L.s("action.cancel"), variant: .ghost) { model.comments.clearSelection() }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.x4)
        .padding(.vertical, Space.sm)
        .elevation(.hairline, surface: .raised, radius: Radius.control)
        .padding(.horizontal, Space.md)
        .padding(.vertical, Space.xs)
    }

    private func save() {
        guard let path = model.selected else { return }
        model.comments.save(path: path, rows: model.rows)
    }
}

struct CommentCard: View {
    let comment: DiffComment
    let remove: () -> Void

    var body: some View {
        HStack(alignment: .top, spacing: Space.sm) {
            KitIcon(.comment, size: .sm, tone: .accent)
            VStack(alignment: .leading, spacing: Space.xxs) {
                HStack(spacing: Space.sm) {
                    KitText(comment.location, .monoSmall, tone: .tertiary, truncation: .head)
                    if comment.stale { Tag(L.s("comments.stale"), tone: .status(.waiting)) }
                }
                KitText(comment.text, .small, lines: 4)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            IconButton(.close, label: L.s("comments.delete"), size: .xs, action: remove)
        }
        .padding(Space.md)
        .elevation(.hairline, surface: .raised, radius: Radius.control)
    }
}
