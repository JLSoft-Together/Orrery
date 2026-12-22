import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceRowView: View {
    let model: DevicesModel
    let row: DeviceRow

    private var sub: String {
        if let a = row.adb { return "\(a.transport) \(a.id)" }
        if let api = row.avd?.api { return "API \(api)" }
        return ""
    }

    private var busy: Bool {
        if let id = row.adb?.id, model.isBusy(id) { return true }
        return false
    }

    private var stateKey: String {
        guard let a = row.adb else { return row.isOnline ? "ready" : "offline" }
        guard a.online else { return "offline" }
        return ["ready", "unauthorized", "offline"].contains(a.state) ? a.state : "unknown"
    }

    private var stateTone: Tone {
        switch stateKey {
        case "ready": .status(.done)
        case "unauthorized": .status(.waiting)
        default: .tertiary
        }
    }

    private var stateIcon: Icon {
        switch stateKey {
        case "ready": .done
        case "unauthorized": .shield
        case "offline": .offline
        default: .unknown
        }
    }

    var body: some View {
        HStack(spacing: Space.md) {
            IconButton(model.isSelected(row.key) ? .checkOn : .checkOff, label: L.s("devices.select"), id: "devices-select-\(row.key)") { model.toggle(row.key) }
            status.frame(width: Size.deviceStatus, alignment: .leading)
            KitIcon(row.kind == .emulator ? .emulator : .device, tone: .secondary)
            VStack(alignment: .leading, spacing: Space.xxs) {
                nameView
                KitText([row.model, sub].joined(separator: " "), .caption, tone: .tertiary)
                if stateKey == "unauthorized" { KitText(L.s("devices.state.unauthorizedHint"), .caption, tone: .status(.waiting), lines: 2) }
            }
            Spacer(minLength: 0)
            if let a = row.adb { Chip(L.s("devices.transport.\(a.transport)"), icon: transportIcon(a), tone: .secondary) }
            actions
        }
        .frame(minHeight: Size.row)
        .padding(.horizontal, Space.md)
        .accessibilityElement(children: .contain)
        .kitID("row", "devices-row.\(row.adb?.id ?? row.key)")
    }

    @ViewBuilder private var nameView: some View {
        if let a = row.adb, model.renaming == a.id {
            @Bindable var m = model
            KitTextField(L.s("devices.rename.field"), text: $m.renameText, autoFocus: true, id: "devices-rename-field") { key in
                switch key {
                case .submit:
                    Task { await model.commitRename() }
                    return true
                case .cancel:
                    model.cancelRename()
                    return true
                default:
                    return false
                }
            }
            KitText(L.s("devices.rename.hint"), .caption, tone: .tertiary)
        } else {
            KitText(row.name, .body)
        }
    }

    private var status: some View {
        HStack(spacing: Space.xs) {
            if busy { KitIcon(.working, size: .sm, tone: .status(.working)) } else { KitIcon(stateIcon, size: .sm, tone: stateTone) }
            KitText(L.s("devices.state.\(stateKey)"), .small, tone: stateTone)
        }
        .accessibilityElement(children: .combine)
    }

    private func transportIcon(_ a: AdbDevice) -> Icon {
        switch a.transport {
        case "wifi": .wifi
        case "emulator": .emulator
        default: .device
        }
    }

    @ViewBuilder private var actions: some View {
        HStack(spacing: Space.xs) {
            if let a = row.adb {
                if a.online && a.state == "ready" {
                    if a.screenOff { KitButton(L.s("devices.screenOn"), icon: .device, disabled: busy, id: "devices-screen-on") { Task { await model.screenOn(a.id) } } }
                    tools(a)
                }
                IconButton(.rename, label: L.f("devices.rename.label", row.name), id: "devices-action-rename") { model.beginRename(a.id) }
                    .disabled(busy || model.renaming != nil)
                ForEach(RowAction.actions(for: a), id: \.self) { act in
                    IconButton(icon(act), label: L.s("devices.action.\(act.rawValue)"), id: "devices-action-\(act.rawValue)") { perform(act, a.id) }
                        .disabled(busy)
                }
            }
            if let avd = row.avd { avdActions(avd, online: row.isOnline) }
        }
        .accessibilityElement(children: .contain)
    }

    private func perform(_ act: RowAction, _ id: String) {
        Task { await model.run(act, id) }
    }

    private func icon(_ a: RowAction) -> Icon {
        switch a {
        case .toWifi: .wifi
        case .disconnect: .offline
        case .reconnect: .refresh
        case .forget: .trash
        }
    }

    @ViewBuilder private func tools(_ a: AdbDevice) -> some View {
        let enabled = model.onTool != nil && !busy
        let caps = model.caps
        if caps.has(.capture) { toolButton(.capture, .camera, "deviceTools.capture.button", enabled) }
        if caps.has(.uiTest) { toolButton(.uiTest, .sliders, "deviceTools.uiTest.button", enabled) }
        if caps.has(.appData) { toolButton(.appData, .data, "appData.button", enabled) }
        if caps.has(.perf) { toolButton(.perf, .quota, "devPerf.button", enabled) }
        if caps.has(.files) { toolButton(.files, .folder, "devFiles.button", enabled) }
    }

    private func toolButton(_ t: DeviceTool, _ icon: Icon, _ key: String, _ enabled: Bool) -> some View {
        IconButton(icon, label: L.s(key), id: "devices-tool-\(t.rawValue)") { model.tool(t, row) }
            .disabled(!enabled)
    }

    @ViewBuilder private func avdActions(_ avd: AvdInfo, online: Bool) -> some View {
        let idle = model.busy == nil
        if online {
            KitButton(L.s("devices.stop"), icon: .stop, disabled: !idle, id: "devices-emulator-stop") { Task { await model.stopAvd(avd.name) } }
        } else {
            KitButton(L.s("devices.start"), icon: .run, disabled: !idle, id: "devices-emulator-start") { Task { await model.startAvd(avd.name, mode: .normal) } }
            KitButton(L.s("devices.cold"), disabled: !idle, id: "devices-emulator-cold") { Task { await model.startAvd(avd.name, mode: .cold) } }
            KitButton(L.s("devices.wipe"), variant: .danger, disabled: !idle, id: "devices-emulator-wipe") { Task { await model.wipeAvd(avd.name) } }
        }
    }
}
