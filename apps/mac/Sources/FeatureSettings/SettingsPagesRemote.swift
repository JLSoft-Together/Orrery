import SwiftUI
import OrreryBridge
import OrreryUI

struct RemotePage: View {
    @Bindable var model: SettingsModel
    @State private var pending: PendingConfirm?

    var body: some View {
        InlineNote(L.s("set.remote.note"), tone: .tertiary).padding(.vertical, Space.sm)
        ConfirmHost(pending: $pending)
        ChannelGate(load: model.channels.load("ccm:remote-status")) { v in
            status(RemoteStatus(v))
            devices(PairedDevice.list(v))
        }
        StatusLine(store: model.channels)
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
            KitToggle(L.s("set.remote.enable"), isOn: Binding(get: { s.enabled }, set: setEnabled))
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

struct DevicesPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        InlineNote(L.s("set.devices.open"), tone: .tertiary).padding(.vertical, Space.sm)
        ChannelGate(load: model.channels.load("ccm:dev-snapshot")) { v in
            let snap = DeviceSnapshot(v)
            ValueRow(title: L.s("set.devices.adb"), value: snap.adb ?? L.s("set.devices.noAdb"))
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
