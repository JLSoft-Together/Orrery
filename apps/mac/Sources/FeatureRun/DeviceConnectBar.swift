import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceConnectBar: View {
    @Bindable var model: DevicesModel
    @AppStorage("ccm.devices.pairOpen") private var pairOpen = false

    private var partialCode: Bool { pairOpen && !model.code.isEmpty && model.code.count < 6 }

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            HStack(spacing: Space.md) {
                KitTextField(L.s("devices.address"), text: $model.address, icon: .wifi, id: "devices-address") { Task { await model.pair() } }
                    .frame(maxWidth: Size.deviceAddress)
                KitButton(L.s("devices.connect.pairToggle"), icon: .secret, id: "devices-pair-toggle") { togglePair() }
                if pairOpen {
                    KitTextField(L.s("devices.connect.pairCode"), text: $model.code, id: "devices-code") { Task { await model.pair() } }
                        .frame(maxWidth: Size.deviceCode)
                        .onChange(of: model.code) { _, v in
                            let clean = String(v.filter { $0.isASCII && $0.isNumber }.prefix(6))
                            if clean != v { model.code = clean }
                        }
                }
                KitButton(L.s("devices.connect"), icon: .wifi, variant: .primary, disabled: !model.canPair || partialCode, id: "devices-connect") { Task { await model.pair() } }
            }
            .accessibilityElement(children: .contain)
            HStack(spacing: Space.md) {
                KitButton(L.s("devices.qr.button"), icon: .qrcode, disabled: !model.available, id: "devices-qr") { toggleQr() }
                    .popover(isPresented: qrBinding, arrowEdge: .bottom) { DeviceQrPopover(model: model) }
                KitButton(L.s("devices.discover"), icon: .live, disabled: !model.available || model.discovering, id: "devices-discover") { Task { await model.discover() } }
                KitButton(L.s("devices.connect.remembered"), icon: .refresh, disabled: !model.available || model.remembered.isEmpty || model.rememberedBusy, id: "devices-remembered") { Task { await model.connectRemembered() } }
                Spacer(minLength: Space.md)
                KitText(L.s("devices.connect.autoConnect"), .small, tone: .secondary)
                KitToggle(L.s("devices.connect.autoConnect"), id: "devices-auto-connect", isOn: Binding(get: { model.autoConnect }, set: { on in Task { await model.setAutoConnect(on) } }))
                    .disabled(!model.available)
            }
            .accessibilityElement(children: .contain)
            hint
        }
    }

    private var qrBinding: Binding<Bool> {
        Binding(get: { model.qrOpen }, set: { open in if !open { Task { await model.closeQr() } } })
    }

    @ViewBuilder private var hint: some View {
        if partialCode {
            InlineNote(L.s("devices.connect.codeLength"), tone: .status(.waiting), icon: .info)
        } else if model.pairedHint {
            InlineNote(L.s("devices.connect.pairedHint"), icon: .info).kitID("status", "devices-paired")
        } else {
            switch model.pairInput {
            case .invalidAddress: InlineNote(L.s("devices.badAddress"), tone: .status(.waiting))
            case .invalidCode: InlineNote(L.s("devices.badCode"), tone: .status(.waiting))
            default: KitText(L.s("devices.addHint"), .caption, tone: .tertiary, lines: 2)
            }
        }
    }

    private func togglePair() {
        pairOpen.toggle()
        if !pairOpen { model.code = "" }
    }

    private func toggleQr() {
        if model.qrOpen { Task { await model.closeQr() } } else { Task { await model.startQr() } }
    }
}

struct DeviceQrPopover: View {
    @Bindable var model: DevicesModel

    private var status: QrStatus? { model.qr?.status ?? (model.qrStarting ? nil : .failed) }
    private var live: Bool { model.qrStarting || (status?.isLive ?? false) }

    var body: some View {
        PopoverCard(width: Size.qrPopover, id: "devices-qr") {
            VStack(alignment: .leading, spacing: Space.md) {
                KitText(L.s("devices.qr.title"), .bodyStrong)
                KitText(L.s("devices.qr.help"), .caption, tone: .secondary, lines: 3)
                tile.frame(maxWidth: .infinity)
                statusRow
                if let d = model.qr?.detail, !live {
                    KitText(d, .monoSmall, tone: .tertiary, lines: 3)
                }
                HStack(spacing: Space.sm) {
                    Spacer(minLength: 0)
                    if !live && status != .connected {
                        KitButton(L.s("devices.qr.retry"), id: "devices-qr-retry") { Task { await model.startQr() } }
                    }
                    KitButton(L.s(live ? "devices.qr.cancel" : "devices.qr.close"), key: .cancel, id: "devices-qr-cancel") { Task { await model.closeQr() } }
                }
                .accessibilityElement(children: .contain)
            }
            .padding(Space.lg)
        }
    }

    @ViewBuilder private var tile: some View {
        if let s = model.qr {
            KitQR(s.payload, name: "devices-qr", fixedContrast: true)
        } else if live {
            ShimmerRows(count: 1)
                .frame(width: Size.qrTile, height: Size.qrTile)
        } else {
            KitIcon(.error, size: .lg, tone: .status(.waiting))
                .frame(width: Size.qrTile, height: Size.qrTile)
        }
    }

    private var statusRow: some View {
        let (icon, tone, text) = presentation
        return HStack(alignment: .top, spacing: Space.sm) {
            KitIcon(icon, size: .sm, tone: tone)
            KitText(text, .small, tone: tone, lines: 3)
            Spacer(minLength: 0)
        }
        .accessibilityElement(children: .combine)
        .kitID("status", "devices-qr")
    }

    private var presentation: (Icon, Tone, String) {
        if let e = model.qrError { return (.error, .status(.waiting), e) }
        let s = status ?? .waiting
        let text = L.s("devices.qr.\(s.rawValue)")
        switch s {
        case .waiting, .pairing, .connecting: return (.working, .secondary, text)
        case .connected: return (.done, .status(.done), text)
        case .failed, .timeout: return (.error, .status(.waiting), text)
        case .cancelled: return (.idle, .secondary, text)
        }
    }
}
