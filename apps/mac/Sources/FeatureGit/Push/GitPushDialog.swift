import SwiftUI
import OrreryBridge
import OrreryUI

struct GitPushDialog: View {
    @Bindable var model: GitPushModel
    static let spotsShown = 5

    var body: some View {
        if let form = model.form {
            DialogCard(.branch, title: L.s("git.m2.push.title"), dismiss: { model.close() }, size: .md, id: "push") {
                if let stop = form.blocked {
                    secrets(stop)
                } else {
                    fields(form)
                }
            } footer: {
                Spacer(minLength: Space.md)
                if form.blocked != nil {
                    KitButton(L.s("git.m2.push.back"), variant: .ghost, key: .cancel, id: "push.back") { Task { await model.back() } }
                    KitButton(L.s("git.m2.push.anyway"), variant: .danger, disabled: !form.canPushAnyway, id: "push.anyway") { Task { await model.submitAnyway() } }
                } else {
                    KitButton(L.s("action.cancel"), variant: .ghost, key: .cancel) { model.close() }
                    KitButton(
                        L.s(form.busy ? (form.scanning ? "git.m2.push.scanning" : "git.m2.push.pushing") : "git.m2.push.action"),
                        variant: .primary, disabled: !form.canPush, key: .confirm, id: "push.confirm"
                    ) { Task { await model.submit() } }
                }
            }
        }
    }

    @ViewBuilder private func fields(_ form: PushForm) -> some View {
        if let p = form.preview, p.remotes.count > 1 {
            FieldGroup(L.s("git.m2.push.remote")) {
                KitMenuButton(form.remote, icon: .branch, variant: .ghost, disabled: form.busy, entries: p.remotes.map { r in
                    MenuEntry(id: r, title: r, icon: .branch) { Task { await model.pickRemote(r) } }
                })
            }
        }
        if let gh = form.accounts {
            FieldGroup(L.s("git.m2b.push.account")) {
                KitMenuButton(gh.title(of: gh.choice), icon: .branch, variant: .ghost, disabled: form.busy || form.savingAccount, entries: ([PushAccounts.auto] + gh.accounts.map(\.id) + [PushAccounts.system]).map { id in
                    MenuEntry(id: id, title: gh.title(of: id), icon: .branch) { Task { await model.pickAccount(id) } }
                })
                if let warning = gh.warning { status(.info, warning) }
            }
        }
        FieldGroup(L.s("git.m2.push.branch")) {
            KitTextField(L.s("git.m2.push.branch"), text: branch, id: "push.branch") { Task { await model.submit() } }
                .disabled(form.busy)
        }
        if form.badName {
            status(.error, L.s("git.error.invalidName"))
        }
        if let p = form.preview {
            KitText(L.f("git.m2.push.route", p.local, form.target), .small, tone: .secondary, truncation: .middle)
            if !p.exists { KitText(L.f("git.m2.push.newBranch", form.remote), .small, tone: .tertiary) }
            KitCheckbox(L.f("git.m2.push.upstream", form.target), id: "push.upstream", isOn: upstream)
                .disabled(form.busy)
        }
        outgoing(form)
        if let command = form.command {
            CodeBlock(command)
        }
        KitText(L.s("git.m2.push.noForce"), .caption, tone: .tertiary, lines: 2)
        if let e = form.failure {
            status(.error, GitPushModel.errorText(e, name: form.target))
        }
    }

    @ViewBuilder private func outgoing(_ form: PushForm) -> some View {
        if form.loading {
            ShimmerRows(count: 3).frame(height: Size.row * 4, alignment: .top)
        } else if let e = form.previewError {
            status(.error, GitPushModel.errorText(e, name: form.target))
        } else if let p = form.current {
            if form.upToDate {
                status(.done, L.f("git.m2.push.nothing", form.target))
            } else {
                KitText(L.f("git.m2.push.outgoing", p.commits.count), .smallStrong)
                ScrollView {
                    VStack(alignment: .leading, spacing: Space.xxs) {
                        ForEach(p.commits) { c in
                            HStack(spacing: Space.sm) {
                                KitText(String(c.hash.prefix(8)), .monoSmall, tone: .tertiary)
                                KitText(c.subject, .small, truncation: .tail)
                                Spacer(minLength: 0)
                            }
                        }
                    }
                }
                .frame(height: Size.row * 4)
                if p.more { KitText(L.f("git.m2.push.more", p.commits.count), .caption, tone: .tertiary) }
            }
        }
    }

    @ViewBuilder private func secrets(_ stop: SecretStop) -> some View {
        status(.error, stop.scanFailed ? L.s("git.m2.push.secretsFailed") : L.f("git.m2.push.secretsTitle", stop.spots.count))
        ForEach(Array(stop.spots.prefix(Self.spotsShown).enumerated()), id: \.offset) { _, s in
            KitText(L.f("git.m2.push.secretsSpot", s.path, s.line, s.kind), .monoSmall, truncation: .middle)
        }
        if stop.spots.count > Self.spotsShown {
            KitText(L.f("git.m2.push.secretsMore", stop.spots.count - Self.spotsShown), .small, tone: .tertiary)
        }
    }

    private func status(_ icon: Icon, _ text: String) -> some View {
        InlineNote(text, tone: icon == .error ? .status(.error) : .secondary, icon: icon)
    }

    private var branch: Binding<String> {
        Binding(get: { model.form?.branch ?? "" }, set: { model.typeBranch($0) })
    }

    private var upstream: Binding<Bool> {
        Binding(get: { model.form?.setUpstream ?? false }, set: { _ in model.toggleUpstream() })
    }
}
