import SwiftUI
import OrreryBridge
import OrreryUI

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
        let tele = model.telegram
        let idle = tele.desk.idle
        SetupHint(L.s("m4.tele.route.hint"))
        if st.routes.isEmpty { SetupHint(L.s("m4.tele.route.empty")) }
        ForEach(st.routes) { route($0, idle: idle) }
        SettingsRow(tele.project.map(TeleState.projectName) ?? L.s("m4.tele.route.noProject"), detail: tele.project) {
            KitButton(L.s("m4.tele.route.pick"), icon: .folder, disabled: !idle, id: "telegram-route-folder") { model.pickRouteFolder() }
        }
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
            ForEach(chats) { c in
                SetupHead(c.title)
                FlowRow {
                    KitButton(L.s("k1.tele.newTopic"), icon: .plus, disabled: !c.ready || !idle, id: "telegram-topic-\(c.id)") { Task { await model.telegram.createTopic(c.id) } }
                    ForEach(c.topics) { t in
                        KitButton(t.name, icon: .send, disabled: !idle, id: "telegram-link-\(c.id)-\(t.id)") { Task { await model.telegram.linkTopic(c.id, thread: t.id) } }
                    }
                }
                .padding(.vertical, Space.sm)
            }
            if chats.contains(where: { !$0.ready }) { SetupHint(L.s("m4.tele.route.needRights")) }
        }
    }
}

struct TelegramAccountRows: View {
    let tele: TelegramModel
    let st: TeleState
    let change: () -> Void

    var body: some View {
        let idle = tele.desk.idle
        SettingsRow(L.s("m4.tele.bot"), detail: st.botLabel ?? L.s("m4.tele.noBot"), stacks: true) {
            HStack(spacing: Space.sm) {
                KitButton(L.s("m4.tele.change"), icon: .secret, disabled: !idle, id: "telegram-token-change") { change() }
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
        if let owner = st.owner {
            SettingsRow(L.s("set.tele.owner"), detail: owner, stacks: true) {
                KitButton(L.s("m4.tele.unpair"), icon: .trash, disabled: !idle, id: "telegram-unpair") { tele.ask(.unpair) }
            }
            if tele.asking == .unpair {
                SetupAskRow(text: L.s("m4.tele.unpairAsk"), yes: L.s("m4.tele.unpair"), id: "telegram-unpair", disabled: !idle) {
                    Task { await tele.confirm() }
                } cancel: {
                    tele.dropAsk()
                }
            }
        }
    }
}
