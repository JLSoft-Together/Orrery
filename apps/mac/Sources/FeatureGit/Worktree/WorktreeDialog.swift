import SwiftUI
import OrreryBridge
import OrreryUI

struct WorktreeDialog: View {
    @Bindable var model: WorktreeModel

    static let height = Size.row * 11
    static let crossHeight = Size.row * 17

    var body: some View {
        if model.open {
            DialogCard(.worktree, title: L.s(model.cross != nil ? "m8.wt.title" : model.config != nil ? "n2.wt.cfg.title" : "m3.wt.title"), dismiss: { model.close() }, size: .xl, id: "worktrees") {
                if let cross = model.cross {
                    WorktreeCrossView(model: cross).frame(height: Self.crossHeight)
                } else {
                    if let note = model.note {
                        InlineNote(note.text, tone: note.error ? .status(.error) : .secondary, icon: note.error ? .error : .done) { model.note = nil }
                    }
                    if model.config != nil {
                        ScrollView {
                            VStack(alignment: .leading, spacing: Space.sm) { WorktreeConfigView(model: model) }
                                .frame(maxWidth: .infinity, alignment: .leading)
                        }
                        .frame(height: Self.height)
                    } else {
                    VStack(alignment: .leading, spacing: Space.xs) {
                        HStack(spacing: Space.sm) {
                            KitTextField(L.s("m3.wt.new.hint"), text: $model.branchName, icon: .branch, id: "m3.wt.branch") { Task { await model.create() } }
                            KitButton(L.s(model.busy == .create ? "m3.wt.new.creating" : "m3.wt.new.submit"), icon: .plus, variant: .primary, disabled: !model.canCreate || model.setupOffer != nil || model.cleanupOffer != nil, id: "m3.wt.create") { Task { await model.create() } }
                        }
                        KitText(model.newPath.map { L.f("m3.wt.new.at", $0) } ?? L.s("m3.wt.new.rule"), .caption, tone: .tertiary, truncation: .middle)
                    }
                    ScrollView {
                        VStack(alignment: .leading, spacing: Space.md) {
                            if let offer = model.setupOffer {
                                WorktreeSetupView(model: model, offer: offer)
                            } else if let offer = model.cleanupOffer {
                                WorktreeCleanupView(model: model, offer: offer)
                            } else {
                                content
                            }
                        }
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .frame(height: Self.height)
                    }
                }
            } footer: {
                if model.config == nil {
                    KitButton(L.s(model.cross == nil ? "m8.wt.open" : "m8.wt.back"), icon: .diff, variant: .ghost, disabled: model.busy != nil, id: "m8.wt.toggle") { model.toggleCross() }
                }
                if model.cross == nil {
                    KitButton(L.s(model.config == nil ? "n2.wt.cfg.open" : "m8.wt.back"), icon: .file, variant: .ghost, disabled: model.busy != nil || model.setupOffer != nil || model.cleanupOffer != nil, id: "n2.wt.cfg.toggle") { model.toggleConfig() }
                }
                if model.cross == nil, model.config == nil {
                    KitButton(L.s("m3.reload"), icon: .refresh, variant: .ghost, disabled: model.busy != nil, id: "m3.wt.reload") { Task { await model.scan(ask: true) } }
                    KitButton(L.f("m3.wt.sweep", model.removable.count), icon: .trash, variant: .danger, disabled: !sweepable, id: "m3.wt.sweep") { Task { await model.sweep() } }
                        .opacity(sweepable ? 1 : 0.45)
                }
                Spacer(minLength: Space.md)
                KitButton(L.s("action.close"), variant: .ghost, key: .cancel) { model.close() }
            }
        }
    }

    private var sweepable: Bool {
        model.busy == nil && model.cleanupOffer == nil && model.setupOffer == nil && !model.removable.isEmpty
    }

    @ViewBuilder private var content: some View {
        switch model.rows {
        case .idle, .loading:
            ShimmerRows(count: 5)
        case .failed(let e):
            RemoteFailure(error: e, mask: model.mask) { Task { await model.scan(ask: true) } }
        case .ready(let rows):
            if rows.isEmpty {
                EmptyState(.worktree, title: L.s("m3.wt.empty"), message: model.repo)
            } else {
                ForEach(rows) { row in
                    WorktreeRowView(model: model, row: row)
                    Hairline()
                }
            }
        }
    }
}

struct WorktreeRowView: View {
    let model: WorktreeModel
    let row: WorktreeRow

    var body: some View {
        let free = model.busy == nil
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.md) {
                KitText(row.name, .bodyStrong, truncation: .middle)
                state
                Spacer(minLength: 0)
            }
            KitText(row.path, .monoSmall, tone: .tertiary, truncation: .middle).help(row.path)
            if let c = model.compare[row.path] {
                KitText(L.f("m3.wt.compare", c.ahead, c.behind, c.files), .small, tone: .secondary)
            }
            if let base = row.mergedInto {
                KitText(L.f("m3.wt.mergedInto", base), .small, tone: .secondary)
            }
            ForEach(model.sessions(in: row)) { session in
                HStack(spacing: Space.sm) {
                    StatusBadge(session.status)
                    KitText(session.title, .small, tone: .secondary)
                }
            }
            if !model.canRemove(row) {
                let why = model.blockers(row).map { L.s(WorktreeText.reasonKey($0)) }.joined(separator: ", ")
                if !why.isEmpty { KitText(L.f("m3.wt.cannotRemove", why), .caption, tone: .tertiary, lines: 3) }
            }
            if model.canMerge(row), model.checklists[row.path] != nil { WorktreeChecklistView(model: model, row: row) }
            HStack(spacing: Space.sm) {
                KitButton(L.s(model.expanded == row.path ? "m3.wt.files.hide" : "m3.wt.files.show"), variant: .ghost, disabled: row.branch == nil, id: "m3.wt.files.\(row.name)") { Task { await model.toggleFiles(row) } }
                Spacer(minLength: Space.sm)
                if model.busy == .merge(row.path) || model.busy == .remove(row.path) { Spinner("wt", size: .sm, tone: .secondary) }
                KitButton(L.s("m3.wt.merge"), icon: .commit, disabled: !free || !model.canMerge(row), id: "m3.wt.merge.\(row.name)") { Task { await model.merge(row, mode: .ff) } }
                KitButton(L.s("m3.wt.squash"), disabled: !free || !model.canMerge(row), id: "m3.wt.squash.\(row.name)") { Task { await model.merge(row, mode: .squash) } }
                KitButton(L.s("m3.wt.remove"), icon: .trash, variant: .danger, disabled: !free || !model.canRemove(row), id: "m3.wt.remove.\(row.name)") { Task { await model.remove(row) } }
                    .opacity(free && model.canRemove(row) ? 1 : 0.45)
            }
            if model.expanded == row.path { files }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(row.name)
    }

    @ViewBuilder private var state: some View {
        switch row.clean {
        case .some(true): RemoteStatusLabel(status: .done, text: L.s("m3.wt.clean"))
        case .some(false): RemoteStatusLabel(status: .error, text: L.s("m3.wt.dirty"))
        case .none: RemoteStatusLabel(status: .unknown, text: L.s("m3.wt.unknownState"))
        }
    }

    @ViewBuilder private var files: some View {
        switch model.files {
        case .idle, .loading:
            ShimmerRows(count: 2)
        case .failed(let e):
            InlineNote(model.errorText(e), tone: .status(.error), icon: .error)
        case .ready(let diff):
            if diff.files.isEmpty { KitText(L.s("m3.wt.files.none"), .small, tone: .tertiary) }
            ForEach(Array(diff.files.prefix(WorktreeFiles.shown).enumerated()), id: \.offset) { _, f in
                HStack(spacing: Space.sm) {
                    KitText(L.s(f.statusKey), .caption, tone: .tertiary).fixedSize()
                    KitText(f.path, .monoSmall, tone: .secondary, truncation: .middle)
                    Spacer(minLength: Space.sm)
                    KitText(f.binary ? L.s("m3.wt.files.binary") : "+\(f.added) -\(f.removed)", .monoSmall, tone: .tertiary).fixedSize()
                }
            }
            if diff.truncated || diff.files.count > WorktreeFiles.shown { KitText(L.s("m3.wt.files.more"), .caption, tone: .tertiary) }
        }
    }
}
