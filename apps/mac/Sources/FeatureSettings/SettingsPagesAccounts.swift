import SwiftUI
import OrreryBridge
import OrreryUI

struct AccountsSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        ChannelGate(load: model.channels.load("ccm:accounts-list")) { v in
            group(v, .claude)
            group(v, .codex)
            KitText(L.s("settings.accounts.note"), .small, tone: .tertiary, lines: 2).padding(.vertical, Space.md)
        }
        .settingsFlash(model.flash == "accounts")
    }

    @ViewBuilder private func group(_ v: JSONValue?, _ p: Provider) -> some View {
        let g = AccountEntry.group(v, provider: p.rawValue)
        SectionLabel(L.s("settings.accounts.\(p.rawValue)"))
        choice(id: "auto", provider: p, name: L.s("set.accounts.auto"), sub: nil, on: g.pick == "auto")
        ForEach(g.rows) { r in
            let name = r.id == "system" ? L.s("settings.accounts.thisMachine") : (r.email ?? r.id)
            let sub = [r.id == "system" ? r.email : nil, r.plan, L.s(r.loggedIn ? "set.accounts.in" : "set.accounts.out")]
                .compactMap { $0 }.joined(separator: ", ")
            choice(id: r.id, provider: p, name: name, sub: sub, on: g.pick == r.id)
        }
    }

    private func choice(id: String, provider: Provider, name: String, sub: String?, on: Bool) -> some View {
        SettingsRow(name, detail: sub) {
            KitButton(L.s(on ? "set.accounts.picked" : "set.accounts.pick"), icon: on ? .done : nil, disabled: on || model.channels.busy != nil) {
                model.channels.start("ccm:accounts-pick", [.string(provider.rawValue), .string(id)], then: .refetch("ccm:accounts-list"))
            }
        }
    }
}

struct IntegrationsSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SectionLabel(L.s("set.int.deepseek"))
        ChannelGate(load: model.channels.load("ccm:deepseek-status")) { v in
            SettingsRow(L.s("set.int.installed")) { YesNo(on: v?["installed"]?.bool ?? false) }
            ValueRow(title: L.s("set.int.version"), value: v?["version"]?.string ?? "-")
            SettingsRow(L.s("set.int.loggedIn")) {
                if let l = v?["loggedIn"]?.bool { YesNo(on: l) } else { KitText(L.s("set.int.na"), .small, tone: .tertiary) }
            }
        }
        .settingsFlash(model.flash == "deepseek")
        SectionLabel(L.s("set.int.github"))
        ChannelGate(load: model.channels.load("ccm:gh-accounts")) { v in
            let list = GitHubAccount.list(v)
            if list.isEmpty { KitText(L.s("set.int.githubEmpty"), .small, tone: .tertiary).padding(.vertical, Space.md) }
            ForEach(list) { a in
                SettingsRow(a.login) {
                    if a.isDefault { Tag(L.s("set.int.default")) }
                }
            }
        }
        .settingsFlash(model.flash == "github")
    }
}

struct DataSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SettingsRow(L.s("set.data.backup"), detail: L.s("set.data.backupHint")) {
            KitButton(L.s("set.data.export"), icon: .exportFile, disabled: model.channels.busy != nil) {
                model.channels.start("ccm:backup-export", [], then: .note)
            }
        }
        .settingsFlash(model.flash == "backup")
        ChannelGate(load: model.channels.load("ccm:capture-get")) { v in
            let c = CaptureInfo(v)
            ValueRow(title: L.s("set.int.capture"), value: c.dir)
            if c.problem { InlineNote(L.s("set.int.captureMissing"), tone: .tertiary, icon: .info) }
        }
        .settingsFlash(model.flash == "capture")
        ChannelGate(load: model.channels.load("ccm:agentdata-state")) { v in
            let places = AgentPlace.list(v)
            if places.isEmpty {
                SettingsRow(L.s("set.data.agent"), detail: L.s("set.data.agentEmpty")) { EmptyView() }
            }
            ForEach(places) { p in
                ValueRow(title: p.agent, value: p.exists ? p.root : L.f("set.data.missing", p.root), detail: L.s("set.data.agent"))
            }
        }
        .settingsFlash(model.flash == "agentData")
        SettingsRow(L.s("set.data.disk"), detail: L.s("set.data.diskOpen")) { EmptyView() }
            .settingsFlash(model.flash == "disk")
    }
}
