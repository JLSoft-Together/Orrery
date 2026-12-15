import SwiftUI
import OrreryBridge
import OrreryUI

struct AccountsPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        InlineNote(L.s("settings.accounts.note"), tone: .tertiary).padding(.vertical, Space.sm)
        ChannelGate(load: model.channels.load("ccm:accounts-list")) { v in
            group(v, .claude)
            group(v, .codex)
            KitText(L.s("set.accounts.addLater"), .small, tone: .tertiary, lines: 2).padding(.vertical, Space.md)
        }
        .settingsFlash(model.flash == "accounts")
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
        StatusLine(store: model.channels)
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

struct IntegrationsPage: View {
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
    }
}

struct DataPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SectionLabel(L.s("set.data.backup"))
        SettingsRow(L.s("set.data.backup"), detail: L.s("set.data.backupHint")) {
            KitButton(L.s("set.data.export"), icon: .exportFile, disabled: model.channels.busy != nil) {
                model.channels.start("ccm:backup-export", [], then: .note)
            }
        }
        .settingsFlash(model.flash == "backup")
        StatusLine(store: model.channels)
        SectionLabel(L.s("set.int.capture"))
        ChannelGate(load: model.channels.load("ccm:capture-get")) { v in
            let c = CaptureInfo(v)
            ValueRow(title: L.s("set.int.captureDir"), value: c.dir)
            if c.problem { InlineNote(L.s("set.int.captureMissing"), tone: .tertiary, icon: .info) }
        }
        .settingsFlash(model.flash == "capture")
        SectionLabel(L.s("set.data.agent"))
        ChannelGate(load: model.channels.load("ccm:agentdata-state")) { v in
            let places = AgentPlace.list(v)
            if places.isEmpty { KitText(L.s("set.data.agentEmpty"), .small, tone: .tertiary).padding(.vertical, Space.md) }
            ForEach(places) { p in
                ValueRow(title: p.agent, value: p.exists ? p.root : L.f("set.data.missing", p.root))
            }
        }
        .settingsFlash(model.flash == "agentData")
        SectionLabel(L.s("set.about.update"))
        ChannelGate(load: model.channels.load("ccm:update-state")) { v in update(UpdateInfo(v)) }
            .settingsFlash(model.flash == "update")
        InlineNote(L.s("set.data.diskOpen"), tone: .tertiary).padding(.vertical, Space.sm).settingsFlash(model.flash == "disk")
    }

    @ViewBuilder private func update(_ u: UpdateInfo) -> some View {
        ValueRow(title: L.s("set.about.current"), value: u.current)
        ValueRow(title: L.s("set.about.latest"), value: u.latest ?? L.s(u.checked ? "set.about.upToDate" : "set.about.notChecked"))
        ValueRow(title: L.s("set.about.phase"), value: u.phase)
        SettingsRow(L.s("set.about.check")) {
            KitButton(L.s("set.about.check"), icon: .refresh, disabled: model.channels.busy != nil) {
                model.channels.start("ccm:update-check", [], then: .store("ccm:update-state"))
            }
        }
    }
}
