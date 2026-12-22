import SwiftUI
import OrreryBridge
import OrreryUI

struct TelegramSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        let tele = model.telegram
        SetupGate(store: model.channels, channel: "ccm:telegram-state", rows: 5) {
            let st = tele.current
            FlowRow {
                ForEach(TeleStep.allCases, id: \.self) { step($0, st) }
            }
            .padding(.vertical, Space.md)
            SetupNoteLine(desk: tele.desk)
            TelegramTokenStep(model: model, st: st)
            TelegramPairStep(model: model, st: st)
            TelegramSwitches(tele: tele, st: st)
            TelegramRoutes(model: model, st: st)
            if let e = st.lastError { InlineNote(e, tone: .status(.error), icon: .toolFailed).padding(.vertical, Space.sm) }
        }
        .settingsFlash(model.flash == "telegram")
    }

    private func step(_ s: TeleStep, _ st: TeleState) -> some View {
        let done = st.done(s), now = st.step == s
        return Chip(L.s(s.key), icon: done ? .done : now ? .waiting : .idle, tone: done ? .status(.done) : now ? .status(.waiting) : .tertiary)
    }
}

struct TelegramTokenStep: View {
    @Bindable var model: SettingsModel
    let st: TeleState

    var body: some View {
        @Bindable var tele = model.telegram
        let idle = tele.desk.idle
        SetupHead(L.s("m4.tele.tokenTitle"))
        if !st.keychain { InlineNote(L.s("m4.tele.err.keychain"), tone: .status(.error), icon: .error) }
        if st.configured, !tele.editing {
            SettingsRow(L.s("m4.tele.bot"), detail: st.botLabel ?? L.s("m4.tele.noBot")) {
                HStack(spacing: Space.sm) {
                    KitButton(L.s("m4.tele.change"), icon: .secret, disabled: !idle, id: "telegram-token-change") { tele.edit(true) }
                    KitButton(L.s("m4.tele.clear"), icon: .trash, disabled: !idle, id: "telegram-token-clear") { tele.ask(.clearToken) }
                }
            }
            if tele.asking == .clearToken {
                SetupAskRow(text: L.s("m4.tele.clearAsk"), yes: L.s("m4.tele.clear"), id: "telegram-clear", disabled: !idle) {
                    Task { await tele.confirm() }
                } cancel: {
                    tele.dropAsk()
                }
            }
        } else {
            SetupHint(L.s("m4.tele.tokenHelp"))
            HStack(spacing: Space.md) {
                KitSecretField(L.s("m4.tele.tokenHint"), text: $tele.token, id: "settings-telegram-token") { Task { await tele.saveToken() } }
                if tele.editing { KitButton(L.s("action.cancel"), id: "telegram-token-cancel") { tele.edit(false) } }
                KitButton(L.s("m4.tele.save"), icon: .secret, variant: .primary, disabled: !st.keychain || !idle, id: "telegram-token-save") { Task { await tele.saveToken() } }
            }
            KitButton(L.s("m4.tele.botfather"), icon: .globe, variant: .ghost, id: "telegram-botfather") { model.openLink(TelegramModel.botFather) }
                .padding(.vertical, Space.sm)
        }
    }
}

struct TelegramPairStep: View {
    @Bindable var model: SettingsModel
    let st: TeleState

    var body: some View {
        let tele = model.telegram
        let idle = tele.desk.idle
        SetupHead(L.s("m4.tele.pairTitle"))
        if let owner = st.owner {
            SettingsRow(L.s("set.tele.owner"), detail: owner) {
                KitButton(L.s("m4.tele.unpair"), icon: .trash, disabled: !idle, id: "telegram-unpair") { tele.ask(.unpair) }
            }
            if tele.asking == .unpair {
                SetupAskRow(text: L.s("m4.tele.unpairAsk"), yes: L.s("m4.tele.unpair"), id: "telegram-unpair", disabled: !idle) {
                    Task { await tele.confirm() }
                } cancel: {
                    tele.dropAsk()
                }
            }
        } else if let p = tele.pairing {
            waiting(p, idle: idle)
        } else {
            SettingsRow(L.s("m4.tele.pairStart"), detail: L.s(st.configured ? "m4.tele.pairHint" : "m4.tele.pairNeedsToken")) {
                KitButton(L.s("m4.tele.pairStart"), icon: .send, disabled: !st.configured || !idle, id: "telegram-pair") { Task { await tele.startPairing() } }
            }
        }
    }

    @ViewBuilder private func waiting(_ p: TelePairing, idle: Bool) -> some View {
        let tele = model.telegram
        InlineNote(L.f("m4.tele.pairWaiting", SetupText.clock(tele.left)), tone: .status(.waiting), icon: .waiting)
        SettingsRow(L.s("m4.tele.pairCode"), detail: L.f("m4.tele.pairHow", p.code, p.bot.map { "@\($0)" } ?? L.s("m4.tele.noBot"))) {
            HStack(spacing: Space.sm) {
                KitText(p.code, .mono, tone: .primary)
                if let link = p.link { KitButton(L.s("m4.tele.pairOpen"), icon: .globe, variant: .primary, id: "telegram-pair-open") { model.openLink(link) } }
                KitButton(L.s("m4.tele.pairStop"), icon: .stop, disabled: !idle, id: "telegram-pair-stop") { Task { await tele.stopPairing() } }
            }
        }
    }
}

struct TelegramSwitches: View {
    let tele: TelegramModel
    let st: TeleState

    var body: some View {
        let idle = tele.desk.idle
        SettingsRow(L.s("set.tele.enabled"), detail: st.configured ? nil : L.s("set.tele.enabledHint")) {
            KitSwitch(L.s("set.tele.enabled"), id: "settings-telegram-enabled", isOn: Binding(get: { st.enabled }, set: { v in Task { await tele.setFlag("enabled", v) } }))
                .disabled(!st.configured || !idle)
        }
        SettingsRow(L.s("set.tele.receiving"), detail: L.s("set.tele.receivingHint")) {
            KitSwitch(L.s("set.tele.receiving"), id: "settings-telegram-receiving", isOn: Binding(get: { st.receiving }, set: { v in Task { await tele.setFlag("receiving", v) } }))
                .disabled(st.owner == nil || !idle)
        }
        SettingsRow(L.s("m4.tele.testTitle"), detail: L.s("m4.tele.testHint")) {
            KitButton(L.s("m4.tele.test"), icon: .send, disabled: !st.configured || st.owner == nil || !idle, id: "telegram-test") { Task { await tele.sendTest() } }
        }
    }
}

struct TelegramRoutes: View {
    @Bindable var model: SettingsModel
    let st: TeleState

    var body: some View {
        @Bindable var tele = model.telegram
        let idle = tele.desk.idle
        SetupHead(L.s("m4.tele.route.title"))
        SetupHint(L.s("m4.tele.route.hint"))
        if st.routes.isEmpty { SetupHint(L.s("m4.tele.route.empty")) }
        ForEach(st.routes) { route($0, idle: idle) }
        SettingsRow(tele.project.map(TeleState.projectName) ?? L.s("m4.tele.route.noProject"), detail: tele.project) {
            KitButton(L.s("m4.tele.route.pick"), icon: .folder, disabled: !idle, id: "telegram-route-folder") { model.pickRouteFolder() }
        }
        HStack(spacing: Space.md) {
            KitTextField(L.s("m4.tele.route.linkHint"), text: $tele.link, id: "telegram-route-link", onSubmit: { Task { await tele.addRoute() } })
            KitButton(L.s("m4.tele.route.add"), icon: .plus, disabled: !idle, id: "telegram-route-add") { Task { await tele.addRoute() } }
        }
        .padding(.vertical, Space.sm)
        SettingsRow(L.s("m4.tele.route.find"), detail: L.s("m4.tele.route.topicHint")) {
            KitButton(L.s("m4.tele.route.find"), icon: .search, disabled: !idle || !st.configured, id: "telegram-discover") { Task { await tele.findGroups() } }
        }
        if let chats = tele.chats { groups(chats, idle: idle) }
    }

    private func route(_ r: TeleRoute, idle: Bool) -> some View {
        let place = r.place ?? "\(r.chat), \(r.thread.map { "#\($0)" } ?? L.s("m4.tele.route.general"))"
        return SettingsRow(r.label, detail: [place, r.error].compactMap { $0 }.joined(separator: ", ")) {
            HStack(spacing: Space.sm) {
                Chip(L.s(r.broken ? "m4.tele.route.broken" : "m4.tele.route.ok"), icon: r.broken ? .error : .done, tone: .status(r.broken ? .error : .done))
                IconButton(.trash, label: "\(L.s("m4.tele.route.remove")), \(r.label)", id: "telegram-route-remove") { Task { await model.telegram.removeRoute(r.project) } }
                    .disabled(!idle)
            }
        }
    }

    @ViewBuilder private func groups(_ chats: [TeleChat], idle: Bool) -> some View {
        if chats.isEmpty {
            SetupHint(L.s("m4.tele.route.noGroups"))
        } else {
            FlowRow {
                ForEach(chats) { c in
                    KitButton(c.title, icon: .plus, disabled: !c.ready || !idle, id: "telegram-topic-\(c.id)") { Task { await model.telegram.createTopic(c.id) } }
                }
            }
            .padding(.vertical, Space.sm)
            if chats.contains(where: { !$0.ready }) { SetupHint(L.s("m4.tele.route.needRights")) }
        }
    }
}
