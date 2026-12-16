import SwiftUI
import OrreryBridge
import OrreryUI

struct StashDialog: View {
    @Bindable var model: ChangesModel

    var body: some View {
        if let ask = model.stashAsk {
            DialogCard(.fixture, title: L.s("git.stash.title"), dismiss: { model.cancelStash() }, id: "stash") {
                if let branch = ask.branch {
                    KitText(L.f("git.stash.branch", branch), .small, tone: .tertiary, truncation: .middle)
                }
                FieldGroup(L.s("git.stash.name")) {
                    KitTextField(L.s("git.stash.name"), text: name, autoFocus: true, id: "stash.name") { submit() }
                }
                if ask.hasUntracked {
                    KitCheckbox(L.s("git.stash.untracked"), id: "stash.untracked", isOn: untracked)
                }
                KitText(L.s("git.stash.hint"), .caption, tone: .tertiary, lines: 3)
            } footer: {
                Spacer(minLength: Space.md)
                KitButton(L.s("action.cancel"), variant: .ghost, key: .cancel) { model.cancelStash() }
                KitButton(L.s("git.stash.confirm"), icon: .fixture, variant: .primary, key: .confirm, id: "stash.confirm") { submit() }
            }
        }
    }

    private var name: Binding<String> {
        Binding(get: { model.stashAsk?.name ?? "" }, set: { model.stashAsk?.name = $0 })
    }

    private var untracked: Binding<Bool> {
        Binding(get: { model.stashAsk?.untracked ?? false }, set: { model.stashAsk?.untracked = $0 })
    }

    private func submit() {
        Task { await model.submitStash() }
    }
}
