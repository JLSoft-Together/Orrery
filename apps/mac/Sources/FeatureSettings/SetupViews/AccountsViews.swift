import SwiftUI
import OrreryBridge
import OrreryUI

struct AccountsSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        let acc = model.accounts
        SetupGate(store: model.channels, channel: "ccm:accounts-list", rows: 4) {
            SetupNoteLine(desk: acc.desk)
            ForEach(acc.blocks) { AccountBlockView(acc: acc, block: $0) }
            SetupHint(L.s("m4.acc.loginHint"))
        }
        .settingsFlash(model.flash == "accounts")
        .onDisappear { model.leaveSetup(.agents) }
    }
}

struct AccountBlockView: View {
    let acc: AccountsModel
    let block: AccountBlock

    var body: some View {
        SectionLabel(L.s("settings.accounts.\(block.provider)"))
        if let auto = block.auto {
            SettingsRow(L.s("set.accounts.auto")) { pick("auto", on: auto, name: L.s("set.accounts.auto")) }
        }
        ForEach(block.rows) { r in
            row(r)
            if acc.removing == AccountRef(provider: block.provider, id: r.id) {
                SetupAskRow(text: L.s("m4.acc.removeAsk"), yes: L.s("m4.acc.remove"), id: "account-remove", disabled: !acc.desk.idle) {
                    Task { await acc.confirmRemove() }
                } cancel: {
                    acc.dropRemove()
                }
            }
        }
        foot
    }

    private func name(_ r: AccountLine) -> String {
        r.isSystem ? L.s("settings.accounts.thisMachine") : (r.email ?? r.id)
    }

    private func detail(_ r: AccountLine) -> String? {
        let text = [r.isSystem ? r.email : nil, r.plan].compactMap { $0 }.joined(separator: ", ")
        return text.isEmpty ? nil : text
    }

    private func pick(_ id: String, on: Bool, name: String) -> some View {
        let title = L.s(on ? "set.accounts.picked" : "set.accounts.pick")
        return KitButton(title, icon: on ? .done : nil, disabled: on || !acc.desk.idle, id: "account-pick-\(block.provider)-\(id)") {
            Task { await acc.pick(block.provider, id) }
        }
        .accessibilityLabel(title + ", " + name)
    }

    private func row(_ r: AccountLine) -> some View {
        let idle = acc.desk.idle
        return VStack(alignment: .leading, spacing: 0) {
            SettingsRow(name(r), detail: detail(r)) {
                HStack(spacing: Space.sm) {
                    Chip(L.s(r.loggedIn ? "set.accounts.in" : "set.accounts.out"), icon: r.loggedIn ? .done : .idle, tone: r.loggedIn ? .status(.done) : .tertiary)
                    if let e = r.expiry {
                        Chip(L.f(e.unit == "m" ? "m4.acc.expiresM" : "m4.acc.expiresH", String(e.value)), icon: .waiting, tone: .status(.waiting))
                    }
                    if r.canRelogin {
                        IconButton(.refresh, label: "\(L.s("m4.acc.relogin")), \(name(r))", id: "account-relogin-\(r.id)") {
                            Task { await acc.relogin(block.provider, r.id) }
                        }
                        .disabled(!idle || acc.waiting(block.provider))
                    }
                    if r.canRemove {
                        IconButton(.trash, label: "\(L.s("m4.acc.remove")), \(name(r))", id: "account-remove-\(r.id)") {
                            acc.askRemove(block.provider, r.id)
                        }
                        .disabled(!idle)
                    }
                    pick(r.id, on: r.picked, name: name(r))
                }
            }
        }
    }

    private func look(_ p: LoginPhase) -> (Icon, Tone) {
        switch p {
        case .waiting: (.waiting, .status(.waiting))
        case .done: (.done, .status(.done))
        case .cancelled: (.idle, .tertiary)
        case .failed, .duplicate: (.error, .status(.error))
        }
    }

    private var foot: some View {
        HStack(spacing: Space.md) {
            if let l = acc.logins[block.provider] {
                let (icon, tone) = look(l.phase)
                InlineNote(L.s(l.key), tone: tone, icon: icon)
                if l.phase == .waiting {
                    KitButton(L.s("action.cancel"), id: "account-login-cancel-\(block.provider)") { Task { await acc.cancelLogin(block.provider) } }
                }
            } else {
                Spacer(minLength: 0)
            }
            KitButton(L.s("m4.acc.add"), icon: .plus, disabled: !acc.desk.idle || acc.waiting(block.provider), id: "account-add-\(block.provider)") {
                Task { await acc.add(block.provider) }
            }
        }
        .padding(.vertical, Space.md)
    }
}

struct IntegrationsSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        @Bindable var gh = model.github
        SectionLabel(L.s("set.int.github"))
        SetupGate(store: model.channels, channel: "ccm:gh-accounts") {
            if gh.rows.isEmpty { SetupHint(L.s("set.int.githubEmpty")) }
            ForEach(gh.rows) { row(gh, $0) }
            SetupHead(L.s("m4.gh.addTitle"))
            SetupHint(L.s("m4.gh.addHint"))
            HStack(spacing: Space.md) {
                KitSecretField(L.s("m4.gh.tokenHint"), text: $gh.token, id: "settings-github-token") { Task { await gh.add() } }
                KitButton(L.s("m4.gh.add"), icon: .secret, variant: .primary, disabled: !gh.desk.idle, id: "settings-github-add") { Task { await gh.add() } }
            }
            KitButton(L.s("m4.gh.create"), icon: .globe, variant: .ghost, id: "settings-github-create") { model.openLink(GitHubModel.tokenURL) }
                .padding(.vertical, Space.sm)
            SetupNoteLine(desk: gh.desk)
        }
        .settingsFlash(model.flash == "github")
        .onDisappear { gh.leave() }
    }

    private func row(_ gh: GitHubModel, _ a: GitHubRow) -> some View {
        SettingsRow(a.login, detail: a.detail) {
            HStack(spacing: Space.sm) {
                if a.isDefault {
                    Chip(L.s("set.int.default"), icon: .done, tone: .status(.done))
                } else {
                    KitButton(L.s("m4.gh.makeDefault"), disabled: !gh.desk.idle, id: "github-default-\(a.id)") { Task { await gh.makeDefault(a.id) } }
                }
                IconButton(.trash, label: "\(L.s("m4.gh.remove")), \(a.login)", id: "github-remove-\(a.id)") { Task { await gh.remove(a.id) } }
                    .disabled(!gh.desk.idle)
            }
        }
    }
}
