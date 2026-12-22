import SwiftUI
import OrreryBridge
import OrreryUI

struct ChangesFileList: View {
    @Bindable var model: ChangesModel

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: Space.sm) {
                SectionLabel(L.s("git.files"))
                Spacer(minLength: 0)
                KitButton(L.s("git.stageAll"), icon: .stage, variant: .ghost, disabled: model.busy || !model.files.contains(where: \.unstaged)) {
                    Task { await model.stageAll() }
                }
            }
            .padding(.horizontal, Space.sm)
            KitList(model.files, spacing: 0) { f in row(f) }
                .frame(maxHeight: .infinity)
            HStack(spacing: Space.sm) {
                KitButton(L.s("git.m2.discardAll"), icon: .discard, variant: .ghost, disabled: !model.canDiscardAll(staged: false), id: "changes.discardAll") {
                    Task { await model.requestDiscardAll(staged: false) }
                }
                KitButton(L.s("git.m2.discardStaged"), variant: .ghost, disabled: !model.canDiscardAll(staged: true), id: "changes.discardStaged") {
                    Task { await model.requestDiscardAll(staged: true) }
                }
                Spacer(minLength: 0)
            }
            .padding(.horizontal, Space.sm)
            if let conflicted = model.conflictedSelection {
                VStack(alignment: .leading, spacing: Space.xs) {
                    KitText(L.s("git.m2.resolve.hint"), .caption, tone: .tertiary, lines: 3)
                    KitButton(L.s("git.m2.resolve"), icon: .done, disabled: model.busy, id: "changes.resolve") {
                        Task { await model.markResolved(conflicted.path) }
                    }
                }
                .padding(.horizontal, Space.md)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            CommitBox(model: model)
        }
        .padding(.vertical, Space.sm)
    }

    private func row(_ f: GitFileChange) -> some View {
        ChangesFileRow(
            file: f, stat: model.stats[f.path], selected: model.selected == f.path, busy: model.busy,
            onSelect: { Task { await model.select(f.path) } },
            onToggleStage: { Task { await model.toggleStage(f.path) } }
        )
    }
}

struct CommitBox: View {
    @Bindable var model: ChangesModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            KitTextArea(
                L.f("git.commit.placeholder", model.currentBranch ?? "HEAD", Shortcut("↩", .command).display),
                text: $model.commitMessage, disabled: model.busy
            ) { Task { await model.commit() } }
            if model.canAmend {
                KitCheckbox(L.s("git.m2.amend"), id: "changes.amend", isOn: Binding(get: { model.amending }, set: { on in Task { await model.setAmend(on) } }))
            }
            HStack(spacing: Space.sm) {
                KitText(L.f("git.staged.count", model.stagedCount), .small, tone: .tertiary)
                Spacer(minLength: 0)
                KitButton(L.s("git.unstageAll"), variant: .ghost, disabled: model.busy || model.stagedCount == 0) {
                    Task { await model.unstageAll() }
                }
                KitButton(L.s(model.amending ? "git.m2.amend.action" : "git.commit"), icon: .commit, variant: .primary, disabled: !model.canCommit) {
                    Task { await model.commit() }
                }
            }
        }
        .padding(Space.md)
        .hairline(.top)
    }
}
