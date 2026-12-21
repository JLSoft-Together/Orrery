import SwiftUI
import OrreryBridge
import OrreryUI

struct GitLogBranchBanners: View {
    @Bindable var refs: GitLogRefsModel

    var body: some View {
        VStack(spacing: 0) {
            if let log = refs.log, let a = log.filters.branch, let b = log.filters.notRef, !a.isEmpty, !b.isEmpty {
                HStack(spacing: Space.md) {
                    KitIcon(.diff, size: .sm, tone: .accent)
                    KitText(L.f("log.branches.comparing", Self.short(a), Self.short(b)), .small, truncation: .middle).frame(maxWidth: .infinity, alignment: .leading)
                    KitButton(L.s("log.branches.swap"), variant: .ghost, id: "git.log.compare.swap") { refs.swapCompare() }
                    KitButton(L.s("log.branches.clear"), variant: .ghost, id: "git.log.compare.clear") { refs.clearCompare() }
                }
                .padding(.horizontal, Space.lg)
                .frame(height: Size.tab)
                .hairline(.bottom)
                .accessibilityElement(children: .contain)
                .accessibilityLabel(L.f("log.branches.comparing", Self.short(a), Self.short(b)))
                .kitID("banner", "git.log.compare")
            }
            if let n = refs.notice {
                InlineNote(n.text, tone: n.error ? .status(.error) : .status(.done), icon: n.error ? .error : .check) { refs.notice = nil }
                    .hairline(.bottom)
                    .kitID("banner", "git.log.branchNotice")
            }
        }
    }

    static func short(_ ref: String) -> String {
        for p in ["refs/heads/", "refs/remotes/", "refs/tags/"] where ref.hasPrefix(p) { return String(ref.dropFirst(p.count)) }
        return ref
    }
}

struct GitLogRefsDialogs: View {
    @Bindable var refs: GitLogRefsModel

    var body: some View {
        ZStack {
            if let ask = refs.newBranch {
                DialogCard(.branch, title: L.s("log.branches.new.title"), dismiss: { refs.newBranch = nil }, size: .md, id: "log.newBranch") {
                    KitText(L.f("log.branches.new.base", ask.baseLabel), .small, tone: .tertiary, truncation: .middle)
                    FieldGroup(L.s("log.branches.new.name")) {
                        KitTextField(L.s("log.branches.new.name"), text: Binding(get: { refs.newBranch?.name ?? "" }, set: { refs.newBranch?.name = $0 }), autoFocus: true, id: "log.newBranch.name") { submit() }
                    }
                    KitCheckbox(L.s("log.branches.new.switch"), id: "log.newBranch.switch", isOn: Binding(get: { refs.newBranch?.checkout ?? true }, set: { refs.newBranch?.checkout = $0 }))
                } footer: {
                    Spacer(minLength: Space.md)
                    KitButton(L.s("action.cancel"), variant: .ghost, key: .cancel) { refs.newBranch = nil }
                    KitButton(L.s("log.branches.new.confirm"), icon: .plus, variant: .primary, key: .confirm, id: "log.newBranch.confirm") { submit() }
                }
            }
            if let t = refs.confirmDelete {
                ConfirmCard(
                    .trash, title: L.s("log.branches.delete.title"), message: L.f("log.branches.delete.message", t.name),
                    confirmTitle: L.s("log.branches.delete.confirm"),
                    confirm: { Task { await refs.confirmDeletion() } }, cancel: { refs.confirmDelete = nil }
                )
            }
        }
    }

    private func submit() { Task { await refs.submitNewBranch() } }
}
