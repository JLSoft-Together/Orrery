import SwiftUI
import OrreryBridge
import OrreryUI

struct ConnectPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SetGroup(L.s("set.tele.title")) {
            ChannelGate(load: model.channels.load("ccm:telegram-state")) { v in TelegramSection(model: model, st: TeleSteps(v)) }
                .settingsFlash(model.flash == "telegram")
        }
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

struct TelegramSection: View {
    @Bindable var model: SettingsModel
    let st: TeleSteps

    private func step(_ done: Bool, _ key: String) -> some View {
        Chip(L.s(key), icon: done ? .done : .idle, tone: done ? .status(.done) : .tertiary)
    }

    var body: some View {
        let busy = model.channels.busy != nil
        FlowRow {
            step(st.bot, "set.tele.step.bot")
            step(st.paired, "set.tele.step.paired")
            step(st.enabled, "set.tele.step.enabled")
            step(st.receiving, "set.tele.step.receiving")
        }
        .padding(.vertical, Space.md)
        SettingsRow(L.s("set.tele.enabled"), detail: st.bot ? nil : L.s("set.tele.enabledHint")) {
            KitSwitch(L.s("set.tele.enabled"), id: "settings-telegram-enabled", isOn: Binding(
                get: { st.enabled },
                set: { v in model.channels.start("ccm:telegram-set", [.object(["enabled": .bool(v)])], then: .refetch("ccm:telegram-state")) }
            ))
            .disabled(!st.bot || busy)
        }
        ValueRow(title: L.s("set.tele.owner"), value: st.owner ?? L.s("set.tele.noOwner"))
        SettingsRow(L.s("set.tele.receiving"), detail: L.s("set.tele.receivingHint")) { YesNo(on: st.receiving) }
        if let e = st.lastError { InlineNote(e, tone: .status(.error), icon: .toolFailed).padding(.vertical, Space.sm) }
        SettingsRow(L.s("set.tele.test")) {
            KitButton(L.s("set.tele.test"), icon: .send, disabled: !st.bot || busy) {
                model.channels.start("ccm:telegram-test", [], then: .note)
            }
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

struct RemoteSection: View {
    @Bindable var model: SettingsModel
    @State private var pending: PendingConfirm?

    var body: some View {
        KitText(L.s("set.remote.note"), .small, tone: .tertiary, lines: 3).padding(.vertical, Space.md)
        ConfirmHost(pending: $pending)
        ChannelGate(load: model.channels.load("ccm:remote-status")) { v in
            status(RemoteStatus(v))
            devices(PairedDevice.list(v))
        }
    }

    private func setEnabled(_ on: Bool) {
        let store = model.channels
        if on {
            pending = PendingConfirm(title: L.s("set.remote.consentTitle"), message: L.s("set.remote.consentBody"), confirmTitle: L.s("set.remote.consentOk")) {
                await store.act("ccm:remote-enable", [.bool(true)], then: .store("ccm:remote-status"))
            }
        } else {
            Task { @MainActor in await store.act("ccm:remote-enable", [.bool(false)], then: .store("ccm:remote-status")) }
        }
    }

    @ViewBuilder private func status(_ s: RemoteStatus) -> some View {
        SettingsRow(L.s("set.remote.enable"), detail: L.s("set.remote.enableHint")) {
            KitSwitch(L.s("set.remote.enable"), id: "settings-remote-enable", isOn: Binding(get: { s.enabled }, set: setEnabled))
                .disabled(model.channels.busy != nil)
        }
        .settingsFlash(model.flash == "remote")
        SettingsRow(L.s("set.remote.listening")) { YesNo(on: s.listening) }
        ValueRow(title: L.s("set.remote.relay"), value: L.s("set.remote.relay.\(s.relay)"))
        ValueRow(title: L.s("set.remote.address"), value: s.addressText)
        if let e = s.error { InlineNote(e, tone: .status(.error), icon: .toolFailed).padding(.vertical, Space.sm) }
    }

    @ViewBuilder private func devices(_ list: [PairedDevice]) -> some View {
        SectionLabel(L.f("set.remote.devicesCount", list.count))
        if list.isEmpty {
            EmptyState(.phone, title: L.s("set.remote.emptyTitle"), message: L.s("set.remote.emptyBody"))
                .frame(maxWidth: .infinity)
                .padding(.vertical, Space.md)
        }
        ForEach(list) { d in
            row(d)
        }
    }

    private func row(_ d: PairedDevice) -> some View {
        SettingsRow(d.name, detail: d.platform.isEmpty ? nil : d.platform) {
            HStack(spacing: Space.md) {
                Tag(L.s("set.remote.role.\(d.role)"))
                Chip(L.s(d.connected ? "set.remote.connected" : "set.remote.idle"), icon: d.connected ? .live : .idle, tone: d.connected ? .status(.working) : .tertiary)
                KitButton(L.s("set.remote.revoke"), icon: .trash, variant: .danger, disabled: model.channels.busy != nil) {
                    let store = model.channels
                    pending = PendingConfirm(title: L.f("set.remote.revokeTitle", d.name), message: L.s("set.remote.revokeBody"), confirmTitle: L.s("set.remote.revoke")) {
                        await store.act("ccm:remote-revoke", [.string(d.id)], then: .refetch("ccm:remote-status"))
                    }
                }
            }
        }
        .settingsFlash(model.flash == "remoteDevices")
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
