import SwiftUI
import OrreryBridge
import OrreryUI

struct StashListDialog: View {
    let model: ChangesModel

    var body: some View {
        if let panel = model.stashes {
            DialogCard(.fixture, title: L.s("git.m2.stash.title"), dismiss: { model.closeStashes() }, size: .md, id: "stashes") {
                if let note = panel.note {
                    InlineNote(note.text, tone: note.error ? .status(.error) : .secondary, icon: note.error ? .error : .done)
                }
                if panel.loading && panel.items.isEmpty {
                    ShimmerRows(count: 3).frame(height: Size.row * 7, alignment: .top)
                } else if panel.items.isEmpty {
                    EmptyState(.fixture, title: L.s("git.m2.stash.empty"), message: model.repo)
                        .frame(height: Size.row * 7)
                } else {
                    ScrollView {
                        VStack(alignment: .leading, spacing: Space.sm) {
                            ForEach(panel.items) { row($0, busy: panel.busy || panel.loading) }
                        }
                    }
                    .frame(height: Size.row * 7)
                }
            } footer: {
                Spacer(minLength: Space.md)
                KitButton(L.s("action.close"), variant: .ghost, key: .cancel) { model.closeStashes() }
            }
        }
    }

    private func row(_ entry: StashEntry, busy: Bool) -> some View {
        HStack(spacing: Space.sm) {
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(entry.title, .small, truncation: .tail)
                KitText(entry.untracked ? entry.branch + " / " + L.s("git.m2.stash.untracked") : entry.branch, .caption, tone: .tertiary, truncation: .middle)
            }
            Spacer(minLength: Space.sm)
            KitButton(L.s("git.m2.stash.apply"), variant: .ghost, disabled: busy, id: "stash.apply.\(entry.index)") { Task { await model.runStash(.apply, entry) } }
            KitButton(L.s("git.m2.stash.pop"), variant: .ghost, disabled: busy, id: "stash.pop.\(entry.index)") { Task { await model.runStash(.pop, entry) } }
            KitButton(L.s("git.m2.stash.drop"), variant: .danger, disabled: busy, id: "stash.drop.\(entry.index)") { Task { await model.runStash(.drop, entry) } }
        }
    }
}
