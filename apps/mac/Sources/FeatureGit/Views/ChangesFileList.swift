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
            KitList(model.files) { f in row(f) }
                .padding(.horizontal, Space.sm)
                .frame(maxHeight: .infinity)
            commitBox
        }
        .padding(.vertical, Space.sm)
    }

    private func row(_ f: GitFileChange) -> some View {
        let name = (f.path as NSString).lastPathComponent
        let dir = (f.path as NSString).deletingLastPathComponent
        return ListRow(name, selected: model.selected == f.path, onTap: { Task { await model.select(f.path) } }) {
            Tag(f.kind.letter, tone: ChangesModel.tone(f.kind), mono: true)
                .accessibilityLabel(L.s("git.kind.\(f.kind.rawValue)") + ", " + L.s("git.stage.\(f.stageState.rawValue)"))
        } trailing: {
            HStack(spacing: Space.xxs) {
                if !dir.isEmpty { KitText(dir, .caption, tone: .tertiary, truncation: .middle).layoutPriority(-1) }
                if f.stageState == .partial { Tag(L.s("git.stage.partial")) }
                IconButton(f.stageState == .staged ? .unstage : .stage, label: L.s(f.stageState == .staged ? "git.unstage.file" : "git.stage.file"), size: .sm) {
                    Task { await model.toggleStage(f.path) }
                }
                .disabled(model.busy)
            }
        }
        .help(f.oldPath.map { "\($0) -> \(f.path)" } ?? f.path)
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
