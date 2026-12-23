import SwiftUI
import OrreryBridge
import OrreryUI

struct CheckpointDialog: View {
    let changes: ChangesModel

    var body: some View {
        if let model = changes.checkpoints {
            CheckpointCard(model: model, title: L.s("git.m2b.cp.title"), id: "checkpoints", dismiss: { changes.closeCheckpoints() })
        }
    }
}

struct CheckpointCard: View {
    let model: CheckpointModel
    let title: String
    let id: String
    var openChanges: (() -> Void)?
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.history, title: title, dismiss: dismiss, size: .xl, id: id) {
            if let note = model.note {
                InlineNote(note.text, tone: note.error ? .status(.error) : .secondary, icon: note.error ? .error : .done)
            }
            if model.foreign {
                InlineNote(L.s("m14.turn.other"), tone: .status(.waiting), icon: .info)
            }
            CheckpointBody(model: model).frame(height: Size.row * 11)
        } footer: {
            KitButton(L.s(model.on == true ? "git.m2b.cp.disable" : "git.m2b.cp.enable"), variant: .ghost, disabled: model.busy || model.on == nil, id: "cp.toggle") { model.askToggle() }
            KitButton(L.s("git.m2b.cp.take"), icon: .history, variant: .ghost, disabled: model.busy || model.on != true, id: "cp.take") { Task { await model.takeNow() } }
            Spacer(minLength: Space.md)
            if let openChanges {
                KitButton(L.s("m14.turn.changes"), icon: .diff, variant: .ghost, disabled: model.busy, id: "cp.changes", action: openChanges)
            }
            KitButton(L.s("action.close"), variant: .ghost, key: .cancel, action: dismiss)
        }
        .overlay { confirm }
    }

    @ViewBuilder private var confirm: some View {
        if model.askingToggle {
            let on = model.on == true
            ConfirmCard(
                .history, title: L.s(on ? "git.m2b.cp.disableTitle" : "git.m2b.cp.enableTitle"),
                message: L.s(on ? "git.m2b.cp.disableBody" : "git.m2b.cp.enableBody"),
                confirmTitle: L.s(on ? "git.m2b.cp.disable" : "git.m2b.cp.enable"), destructive: on,
                confirm: { Task { await model.toggle() } }, cancel: { model.askingToggle = false }
            )
        }
    }
}

struct CheckpointBody: View {
    let model: CheckpointModel

    var body: some View {
        if model.loading && model.list.isEmpty {
            ShimmerRows().frame(maxHeight: .infinity, alignment: .top)
        } else if let error = model.error {
            EmptyState(.error, title: L.s("git.m2b.cp.failed"), message: error) {
                KitButton(L.s("action.retry"), icon: .refresh) { Task { await model.load() } }
            }
        } else if model.list.isEmpty {
            EmptyState(.history, title: L.s(model.on == true ? "git.m2b.cp.empty" : "git.m2b.cp.off"), message: L.s(model.on == true ? "git.m2b.cp.emptyBody" : "git.m2b.cp.enableBody"))
        } else {
            HStack(spacing: 0) {
                ScrollView {
                    VStack(alignment: .leading, spacing: Space.xxs) {
                        ForEach(model.list) { item in row(item) }
                    }
                    .padding(.trailing, Space.sm)
                }
                .frame(width: Size.orbitCard)
                .hairline(.trailing)
                detail.padding(.leading, Space.md).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            }
        }
    }

    private func row(_ item: Checkpoint) -> some View {
        let label = CheckpointLabel.parse(item.label)
        let kind = ["before", "after", "manual"].contains(label.kind) ? L.s("git.m2b.cp.kind.\(label.kind)") : label.kind
        return ListRow(
            label.title.isEmpty ? kind : kind + ": " + model.mask(label.title), selected: model.picked == item.id, style: .files,
            onTap: { Task { await model.pick(item.id) } }
        ) {
            KitIcon(.history, size: .md, tone: .tertiary)
        } trailing: {
            KitText(Format.age(Date(timeIntervalSince1970: item.at / 1000)), .caption, tone: .tertiary)
        }
    }

    @ViewBuilder private var detail: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            if model.pair != nil {
                Segmented(CheckpointScope.allCases.map { ($0, L.s("git.m2b.cp.scope.\($0.rawValue)")) }, selection: Binding(
                    get: { model.scope }, set: { s in model.pickScope(s) }
                ))
            }
            KitText(L.s(model.scope == .turn ? "git.m2b.cp.turnHint" : "git.m2b.cp.sinceHint"), .caption, tone: .tertiary, lines: 2)
            if let diff = model.diff {
                hunks(diff)
            } else if model.filesLoading {
                ShimmerRows(count: 5).frame(maxHeight: .infinity, alignment: .top)
            } else if let error = model.filesError {
                InlineNote(error, tone: .status(.error), icon: .error)
            } else if model.files.isEmpty {
                KitText(L.s("git.m2b.cp.same"), .small, tone: .secondary)
            } else {
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: Space.xs) {
                        ForEach(model.files) { file($0) }
                    }
                }
            }
        }
    }

    private func file(_ f: CheckpointFile) -> some View {
        HStack(spacing: Space.sm) {
            Tag(f.status, tone: f.status == "A" ? .status(.done) : f.status == "D" ? .status(.error) : .status(.waiting))
            KitText(f.path, .small, truncation: .middle).help(f.path)
            Spacer(minLength: Space.sm)
            if let a = f.added, let r = f.removed {
                KitText("+" + String(a), .monoSmall, tone: .status(.done))
                KitText("-" + String(r), .monoSmall, tone: .status(.error))
            }
            if model.scope == .turn {
                KitButton(L.s("git.m2b.cp.hunks"), icon: .diff, variant: .ghost, disabled: model.busy || f.status == "D", id: "cp.hunks.\(f.path)") { Task { await model.openDiff(f.path) } }
            } else {
                if f.status == "M" {
                    KitButton(L.s("git.m2b.cp.hunks"), icon: .diff, variant: .ghost, disabled: model.busy, id: "cp.hunks.\(f.path)") { Task { await model.openDiff(f.path) } }.fixedSize()
                }
                KitButton(L.s("git.m2b.cp.restore"), icon: .discard, variant: .danger, disabled: model.busy, id: "cp.restore.\(f.path)") { Task { await model.restore(f.path) } }.fixedSize()
            }
        }
    }

    @ViewBuilder private func hunks(_ diff: CheckpointFileDiff) -> some View {
        HStack(spacing: Space.sm) {
            KitButton(L.s("git.m2b.cp.back"), variant: .ghost, id: "cp.back") { model.closeDiff() }
            KitText(diff.path, .small, tone: .secondary, truncation: .middle)
        }
        if diff.loading {
            ShimmerRows(count: 6).frame(maxHeight: .infinity, alignment: .top)
        } else if diff.failed {
            EmptyState(.error, title: L.s("git.m2b.cp.error.failed"), message: diff.path) {
                KitButton(L.s("action.retry"), icon: .refresh) { Task { await model.openDiff(diff.path) } }
            }
        } else if diff.tooLarge {
            EmptyState(.binary, title: L.s("git.m2b.cp.tooLarge"), message: diff.path)
        } else if diff.patch.hunks.isEmpty {
            EmptyState(.file, title: L.s("git.m2b.cp.noHunks"), message: diff.path)
        } else {
            CodeLines(Self.lines(diff.patch, mask: model.mask), style: CodeLineStyle(wrap: true)) { line in
                if line.tone == .hunk {
                    HStack {
                        Spacer(minLength: Space.sm)
                        KitButton(L.s("git.m2b.cp.revertHunk"), icon: .discard, variant: .danger, disabled: model.busy || !model.canRevert, id: "cp.revert.\(line.id / Self.hunkStride)") { Task { await model.revertHunk(line.id / Self.hunkStride) } }
                    }
                    .padding(.horizontal, Space.md)
                    .padding(.vertical, Space.xxs)
                }
            }
            .kitSurface(.sunken)
        }
    }

    static let hunkStride = 1_000_000

    static func lines(_ patch: DiffPatch, mask: (String) -> String = { $0 }) -> [CodeLine] {
        patch.hunks.enumerated().flatMap { index, hunk in
            DiffMask.lines(hunk, mask).enumerated().map { n, text in
                let tone: CodeLineTone = n == 0 ? .hunk : text.hasPrefix("+") ? .added : text.hasPrefix("-") ? .removed : text.hasPrefix("\\") ? .meta : .plain
                return CodeLine(id: index * hunkStride + n, gutter: "", text: n == 0 || text.isEmpty ? text : String(text.dropFirst()), tone: tone)
            }
        }
    }
}
