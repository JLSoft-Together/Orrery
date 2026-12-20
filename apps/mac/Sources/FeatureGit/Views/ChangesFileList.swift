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
            commitBox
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

    private var commitBox: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            KitTextArea(
                L.f("git.commit.placeholder", model.currentBranch ?? "HEAD", Shortcut("↩", .command).display),
                text: $model.commitMessage, disabled: model.busy
            ) { Task { await model.commit() } }
            HStack(spacing: Space.sm) {
                KitText(L.f("git.staged.count", model.stagedCount), .small, tone: .tertiary)
                Spacer(minLength: 0)
                KitButton(L.s("git.unstageAll"), variant: .ghost, disabled: model.busy || model.stagedCount == 0) {
                    Task { await model.unstageAll() }
                }
                KitButton(L.s("git.commit"), icon: .commit, variant: .primary, disabled: !model.canCommit) {
                    Task { await model.commit() }
                }
            }
        }
        .padding(Space.md)
        .hairline(.top)
    }
}
