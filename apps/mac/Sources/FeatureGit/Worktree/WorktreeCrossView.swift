import SwiftUI
import OrreryBridge
import OrreryUI

struct WorktreeCrossView: View {
    let model: WorktreeCrossModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            picker
            KitText(L.s("m8.wt.rule"), .caption, tone: .tertiary, lines: 3)
            if let note = model.note {
                InlineNote(note.text, tone: note.error ? .status(.error) : .secondary, icon: note.error ? .error : .done) { model.note = nil }
            }
            ForEach(model.agentsInTarget) { session in
                InlineNote(L.f("m8.wt.agent", session.title), tone: .status(.waiting), icon: .info)
            }
            content.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
        .task {
            if case .idle = model.sides { await model.start() }
        }
    }

    private var picker: some View {
        let options = (model.sides.value ?? []).map { SelectOption($0.path, $0.name) }
        return HStack(spacing: Space.sm) {
            KitText(L.s("m8.wt.from"), .small, tone: .secondary).fixedSize()
            KitSelect(L.s("m8.wt.from"), id: "m8.wt.from", placeholder: L.s("m8.wt.pick"), options: options, selection: Binding(get: { model.from }, set: { choose(from: $0) }))
            KitText(L.s("m8.wt.into"), .small, tone: .secondary).fixedSize()
            KitSelect(L.s("m8.wt.into"), id: "m8.wt.into", placeholder: L.s("m8.wt.pick"), options: options, selection: Binding(get: { model.into }, set: { choose(into: $0) }))
        }
        .disabled(model.taking)
    }

    private func choose(from path: String?) {
        Task { await model.choose(from: path) }
    }

    private func choose(into path: String?) {
        Task { await model.choose(into: path) }
    }

    @ViewBuilder private var content: some View {
        switch model.sides {
        case .idle, .loading:
            ShimmerRows(count: 5)
        case .failed(let e):
            RemoteFailure(error: e, mask: model.mask) { Task { await model.start() } }
        case .ready(let sides):
            if sides.count < 2 {
                EmptyState(.worktree, title: L.s("m8.wt.title"), message: L.s("m8.wt.needTwo"))
            } else if model.pair == nil {
                EmptyState(.worktree, title: L.s("m8.wt.title"), message: L.s("m8.wt.samePick"))
            } else {
                files
            }
        }
    }

    @ViewBuilder private var files: some View {
        switch model.files {
        case .idle, .loading:
            ShimmerRows(count: 5)
        case .failed(let e):
            RemoteFailure(error: e, mask: model.mask) { Task { await model.compare() } }
        case .ready(let diff):
            if diff.files.isEmpty {
                EmptyState(.worktree, title: L.s("m8.wt.title"), message: L.s("m8.wt.identical"))
            } else {
                VStack(alignment: .leading, spacing: Space.xs) {
                    if diff.truncated { KitText(L.s("m3.wt.files.more"), .caption, tone: .tertiary) }
                    KitBigList(diff.files.enumerated().map { CrossRow(id: $0.offset, file: $0.element) }, name: "wt-cross", spacing: Space.xxs) { row in
                        fileRow(row.file)
                    }
                    .frame(height: Size.row * 4)
                    Hairline()
                    patch
                }
            }
        }
    }

    private func fileRow(_ f: WorktreeFile) -> some View {
        ListRow(f.path, depth: 0, fold: nil, selected: model.selected == f.path, style: .files, onTap: { Task { await model.select(f) } }, onFold: {}) {
            KitText(L.s(f.status == "D" ? "m8.wt.onlyTarget" : f.statusKey), .caption, tone: .tertiary).fixedSize()
        } trailing: {
            KitText(f.binary ? L.s("m3.wt.files.binary") : "+\(f.added) -\(f.removed)", .monoSmall, tone: .tertiary).fixedSize()
        }
        .help(f.path)
    }

    @ViewBuilder private var patch: some View {
        switch model.patch {
        case .idle:
            KitText(L.s("m8.wt.pickFile"), .small, tone: .tertiary)
        case .loading:
            ShimmerRows(count: 4)
        case .failed(let e):
            InlineNote([L.s(CrossText.errorKey(e.code)), e.detail.map(model.mask) ?? ""].filter { !$0.isEmpty }.joined(separator: " "), tone: .status(.error), icon: .error)
        case .ready(let p):
            VStack(alignment: .leading, spacing: Space.xs) {
                HStack(spacing: Space.sm) {
                    KitText(L.s(p.file.status == "D" ? "m8.wt.deleteHint" : "m8.wt.legend"), .caption, tone: .tertiary, lines: 2)
                    Spacer(minLength: Space.sm)
                    if model.taking { Spinner("wt-take", size: .sm, tone: .secondary) }
                    takeButton(p)
                }
                undoRow
                if p.tooLarge {
                    InlineNote(L.s("m8.wt.tooLarge"), tone: .status(.waiting), icon: .info)
                } else {
                    if p.cut { KitText(L.s("m8.preview.cut"), .caption, tone: .tertiary) }
                    CodeView(p.lines, style: CodeLineStyle(wrap: true), minimap: false).kitSurface(.sunken)
                }
            }
        }
    }
}

extension WorktreeCrossView {
    @ViewBuilder fileprivate func takeButton(_ p: CrossPatch) -> some View {
        if p.file.status == "D" {
            KitButton(L.f("m8.wt.takeDelete", model.intoSide?.branch ?? ""), icon: .discard, variant: .danger, disabled: !model.canTake, id: "m8.wt.take") { Task { await model.take() } }
        } else {
            KitButton(L.s("m8.wt.take"), icon: .jump, disabled: !model.canTake, id: "m8.wt.take") { Task { await model.take() } }
        }
    }

    @ViewBuilder fileprivate var undoRow: some View {
        if let undo = model.undo {
            HStack(spacing: Space.sm) {
                KitButton(L.s("m8.wt.undo"), icon: .discard, variant: undo.deletes ? .danger : .ghost, disabled: model.taking, id: "m8.wt.undo") { Task { await model.undoTake() } }
                if undo.deletes {
                    InlineNote(L.s("m8.wt.undoHintDeletes"), tone: .status(.waiting), icon: .info)
                } else {
                    KitText(L.s("m8.wt.undoHint"), .caption, tone: .tertiary, lines: 2)
                }
            }
        }
    }
}

struct CrossRow: Identifiable, Equatable {
    var id: Int
    var file: WorktreeFile
}
