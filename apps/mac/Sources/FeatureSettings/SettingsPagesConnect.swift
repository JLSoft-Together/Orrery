import SwiftUI
import OrreryBridge
import OrreryUI

struct ConnectPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SetGroup(L.s("set.tele.title")) {
            TelegramSection(model: model)
            TelegramExtras(model: model)
        }
        .onAppear { model.enterSetup(.connect) }
        .onDisappear { model.leaveSetup(.connect) }
        SetGroup(L.s("set.notify.phone")) {
            ChannelGate(load: model.channels.load("ccm:phone-state")) { v in PhonePushSection(v: v) }
                .settingsFlash(model.flash == "phone")
        }
        SetGroup(L.s("set2.group.remote")) {
            if let lock = model.lock(.remote) {
                SetLockNote(lock: lock)
            } else {
                RemoteSection(model: model)
            }
        }
        if model.lock(.remote) == nil {
            RemoteExtraGroups(model: model)
        }
        SetGroup(L.s("set2.group.android")) {
            if let lock = model.lock(.devices) {
                SetLockNote(lock: lock)
            } else {
                DevicesSection(model: model)
            }
        }
        StatusLine(store: model.channels)
        SetAdvanced(model: model, page: .connect) {
            IntegrationsSection(model: model)
        }
    }
}

struct PhonePushSection: View {
    let v: JSONValue?

    var body: some View {
        SettingsRow(L.s("set.phone.enabled")) { YesNo(on: v?["enabled"]?.bool ?? false) }
        SettingsRow(L.s("set.phone.configured")) { YesNo(on: v?["configured"]?.bool ?? false) }
        ValueRow(title: L.s("set.phone.channel"), value: v?["channel"]?.string ?? "ntfy")
        ValueRow(title: L.s("set.phone.idle"), value: L.f("set.minutes", v?["idleMinutes"]?.int ?? 0))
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
