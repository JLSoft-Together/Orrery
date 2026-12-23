import SwiftUI
import OrreryBridge
import OrreryUI

private typealias D = Dim.SettingsPage

struct RemotePage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        VStack(alignment: .leading, spacing: D.sectionGap) {
            if let lock = model.lock(.remote) {
                SetGroup(L.s("set2.group.remote")) { SetLockNote(lock: lock) }
            } else {
                tabBody
            }
            StatusLine(store: model.channels)
        }
        .onAppear { model.enterSetup(.remote) }
        .onDisappear { model.leaveSetup(.remote) }
    }

    @ViewBuilder private var tabBody: some View {
        switch model.tab {
        case "away":
            SetGroup(L.s("set2.group.remote")) { RemoteAwaySection(model: model) }
            RemoteAwayGroups(model: model)
        case "share":
            RemoteShareGroups(model: model)
        case "security":
            SetGroup(L.s("k1.tab.security")) {
                RemoteAccess(remote: model.remote, store: model.channels, flash: model.flash)
            }
        default:
            SetGroup(L.s("set2.group.remote")) { RemoteSection(model: model) }
        }
    }
}

struct TelegramPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        VStack(alignment: .leading, spacing: D.sectionGap) {
            tabBody
            StatusLine(store: model.channels)
        }
        .onAppear { model.enterSetup(.telegram) }
        .onDisappear { model.leaveSetup(.telegram) }
    }

    @ViewBuilder private var tabBody: some View {
        switch model.tab {
        case "times":
            gated("k1.tab.times") { _ in TelegramExtras(model: model) }
        case "routes":
            gated("k1.tab.routes") { TelegramRoutes(model: model, st: $0) }
        case "templates":
            gated("k1.tab.templates") { st in
                if let list = st.templates { TelegramTemplates(tele: model.telegram, list: list) }
            }
        default:
            bot.settingsFlash(model.flash == "telegram")
        }
    }

    private var bot: some View {
        let tele = model.telegram
        return SetGroup(L.s("set.tele.title")) {
            SetupGate(store: model.channels, channel: "ccm:telegram-state", rows: 4) {
                let st = tele.current
                if !st.keychain { InlineNote(L.s("m4.tele.err.keychain"), tone: .status(.error), icon: .error) }
                if !st.configured || st.owner == nil { connect }
                if st.configured {
                    TelegramAccountRows(tele: tele, st: st) {
                        model.open(.telegram)
                        tele.edit(true)
                    }
                    TelegramSwitches(tele: tele, st: st)
                }
                if let e = st.lastError { InlineNote(e, tone: .status(.error), icon: .toolFailed) }
                SetupNoteLine(desk: tele.desk)
            }
        }
    }

    private var connect: some View {
        KitButton(L.s("k1.card.telegram.connect"), icon: .send, variant: .primary, id: "telegram-connect") { model.open(.telegram) }
            .padding(.vertical, Space.md)
    }

    private func gated<Content: View>(_ titleKey: String, @ViewBuilder content: @escaping (TeleState) -> Content) -> some View {
        SetGroup(L.s(titleKey)) {
            SetupGate(store: model.channels, channel: "ccm:telegram-state", rows: 3) {
                let st = model.telegram.current
                if st.configured {
                    content(st)
                } else {
                    SetupHint(L.s("k1.tele.needBot"))
                    connect
                }
                SetupNoteLine(desk: model.telegram.desk)
            }
        }
    }
}

struct AndroidPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        VStack(alignment: .leading, spacing: D.sectionGap) {
            SetGroup(L.s("set2.group.android")) {
                if let lock = model.lock(.devices) {
                    SetLockNote(lock: lock)
                } else {
                    DevicesSection(model: model)
                }
            }
            StatusLine(store: model.channels)
        }
    }
}

struct DevicesSection: View {
    @Bindable var model: SettingsModel

    var body: some View {
        if let panel = model.devicesPanel {
            panel().settingsFlash(model.flash == "devices")
        } else {
            readOnly
        }
        if let v = model.channels.value("ccm:dev-snapshot") {
            agentInput(DeviceSnapshot(v).agentInput)
        }
    }

    private func agentInput(_ on: Bool) -> some View {
        SettingsRow(L.s("set.devices.agentInput"), detail: L.s("set.devices.agentInputHint")) {
            KitSwitch(L.s("set.devices.agentInput"), id: "settings-device-agent-input", isOn: Binding(get: { on }, set: { next in
                model.channels.start("ccm:dev-agent-input", [.bool(next)], then: .refetch("ccm:dev-snapshot"))
            }))
            .disabled(model.channels.busy != nil)
        }
        .settingsFlash(model.flash == "deviceAgentInput")
    }

    private var readOnly: some View {
        ChannelGate(load: model.channels.load("ccm:dev-snapshot")) { v in
            let snap = DeviceSnapshot(v)
            ValueRow(title: L.s("set.devices.adb"), value: snap.adb ?? L.s("set.devices.noAdb"), detail: L.s("set.devices.open"))
                .settingsFlash(model.flash == "devices")
            if snap.devices.isEmpty {
                KitText(L.s("set.devices.none"), .small, tone: .tertiary).padding(.vertical, Space.md)
            }
            ForEach(snap.devices) { d in
                ValueRow(title: d.name, value: d.state)
            }
        }
    }
}
