import SwiftUI
import OrreryBridge
import OrreryUI

struct GitLogDiffPanel: View {
    @Bindable var model: GitLogModel
    @AppStorage(Prefs.codeWrap) private var wrap = true

    var body: some View {
        VStack(spacing: 0) {
            header
            diffBody.frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .kitSurface(.surface)
        .accessibilityElement(children: .contain)
        .kitID("pane", "git.log.diff")
    }

    private var header: some View {
        HStack(spacing: Space.sm) {
            if model.diffFull {
                IconButton(.chevronLeft, label: L.s("log.diff.back"), id: "git.log.diff.back") { model.closeFull() }
            }
            if let f = model.shown {
                KitText(L.f("log.diff.title", f.path, String((model.selected ?? "").prefix(8))), .small, tone: .secondary, truncation: .middle).help(f.path)
            }
            Spacer(minLength: Space.sm)
            if model.files.count > 1 {
                IconButton(.chevronUp, label: L.s("log.diff.prevFile"), size: .sm, id: "git.log.diff.prevFile") { model.stepFile(-1) }
                    .disabled(model.shownIndex == 0)
                KitText(L.f("log.diff.position", model.shownIndex + 1, model.files.count), .caption, tone: .tertiary)
                IconButton(.chevronDown, label: L.s("log.diff.nextFile"), size: .sm, id: "git.log.diff.nextFile") { model.stepFile(1) }
                    .disabled(model.shownIndex >= model.files.count - 1)
            }
            if model.blockCount > 0 {
                KitText(L.f("diff.change.position", model.currentBlock + 1, model.blockCount), .caption, tone: .tertiary)
                IconButton(.chevronUp, label: L.s("diff.change.prev"), size: .sm, id: "diff.prev") { model.stepBlock(-1) }
                IconButton(.chevronDown, label: L.s("diff.change.next"), size: .sm, id: "diff.next") { model.stepBlock(1) }
            }
            if model.diffFull {
                IconButton(.up, label: L.s("log.diff.newerCommit"), size: .sm, id: "git.log.diff.newer") { model.stepCommit(-1) }
                    .disabled(!model.hasNewer)
                IconButton(.down, label: L.s("log.diff.olderCommit"), size: .sm, id: "git.log.diff.older") { model.stepCommit(1) }
                    .disabled(!model.hasOlder)
            }
            Segmented(DiffLayoutMode.allCases.map { ($0, L.s("diff.layout.\($0.rawValue)")) }, selection: Binding(
                get: { model.diffLayout }, set: { model.setDiffLayout($0) }
            ), label: L.s("log.diff.layout"))
            if !model.diffFull {
                IconButton(.expand, label: L.s("log.diff.expand"), size: .sm, id: "git.log.diff.expand") { if let f = model.shown { model.openFile(f, full: true) } }
                IconButton(.close, label: L.s("log.diff.hidePreview"), size: .sm, id: "git.log.diff.hide") { model.togglePreview() }
            }
        }
        .padding(.horizontal, Space.lg)
        .paneHeadHeight()
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
    }

    @ViewBuilder private var diffBody: some View {
        switch model.diffPhase {
        case .idle, .loading:
            ShimmerRows().padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
        case .binary:
            EmptyState(.binary, title: L.s("log.diff.binary"), message: "")
        case .tooLarge:
            EmptyState(.file, title: L.s("log.diff.tooLarge"), message: "")
        case .empty:
            EmptyState(.file, title: L.s("log.diff.empty"), message: "")
        case .error:
            EmptyState(.error, title: L.s("log.error.failed"), message: "")
        case .ready:
            if let picture = model.logPicture {
                PictureDiffView(picture: picture)
            } else if model.diffLayout == .split {
                split
            } else {
                inline
            }
        }
    }

    private var inline: some View {
        DiffView(
            model.diffItems, style: CodeLineStyle(language: model.language, wrap: wrap, twoGutters: true),
            current: model.blockCount > 0 ? model.currentBlock : nil,
            onExpand: { model.expandDiff($0) }, onFocus: { model.focusBlock($0) },
            below: { _ in EmptyView() }, gap: { _ in EmptyView() }
        )
        .kitSurface(.sunken)
    }

    private var split: some View {
        SplitDiffView(
            model.diffSplit, current: model.blockCount > 0 ? model.currentBlock : nil,
            sides: (model.rootCommit ? L.s("log.diff.noParent") : String((model.selected ?? "").prefix(8)) + "^", String((model.selected ?? "").prefix(8))),
            popup: $model.popupBlock,
            onExpand: { model.expandDiff($0) }, onFocus: { model.focusBlock($0) }
        ) { block in
            if let info = model.popupInfo(block) {
                HunkPopup(
                    info: info, rollbackBlocked: nil, canRollback: false,
                    onStep: { d in
                        let next = HunkPopupText.step(block, delta: d, total: info.total)
                        model.focusBlock(next)
                        model.popupBlock = next
                    },
                    onRollback: {}, onClose: { model.popupBlock = nil }
                )
            }
        }
        .kitSurface(.sunken)
    }
}
