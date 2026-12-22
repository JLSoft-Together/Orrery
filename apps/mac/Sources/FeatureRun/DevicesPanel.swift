import SwiftUI
import OrreryBridge
import OrreryUI

public struct DevicesPanel: View {
    @Bindable var model: DevicesModel
    let embedded: Bool

    public init(model: DevicesModel, embedded: Bool = false) {
        self.model = model
        self.embedded = embedded
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.xl) {
            if let e = model.unavailable {
                unavailable(e)
            } else {
                if embedded { toolbar }
                KitText(model.adbVersion.map { "adb \($0)" } ?? L.s("devices.noAdb"), .caption, tone: .tertiary)
                if model.addOpen { DeviceConnectBar(model: model) }
                status
                list
                if !embedded { KitText(L.s("devices.gaps"), .caption, tone: .tertiary, lines: 2) }
            }
        }
        .task {
            guard embedded else { return }
            model.listen()
            await model.reload()
        }
        .onDisappear { if embedded { model.unlisten() } }
        .kitID("panel", embedded ? "settings-devices" : "devices")
    }

    @ViewBuilder private func unavailable(_ e: ChannelError) -> some View {
        let text = L.s(e.key) + (e.detail.isEmpty ? "" : " " + e.detail)
        if embedded {
            InlineNote(text, tone: .status(.waiting), icon: .offline)
        } else {
            EmptyState(.device, title: L.s("devices.off.title"), message: text)
        }
    }

    private var toolbar: some View {
        HStack(spacing: Space.md) {
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(L.s("devices.title"), .bodyStrong)
                KitText(L.f("devices.subtitle", model.rows.count), .small, tone: .secondary)
            }
            Spacer(minLength: Space.md)
            DeviceMenuButton()
            KitButton(L.s("devices.add"), icon: .plus, id: "devices-add") { model.addOpen.toggle() }
            if model.onConnectPhone != nil { connectPhone(primary: true) }
            IconButton(.refresh, label: L.s("devices.reload"), id: "devices-reload") { Task { await model.reload() } }
        }
        .accessibilityElement(children: .contain)
    }

    private func connectPhone(primary: Bool, id: String = "devices-connect-phone") -> some View {
        KitButton(L.s("devices.connectPhone"), icon: .device, variant: primary ? .primary : .secondary, id: id) { model.onConnectPhone?() }
    }

    @ViewBuilder private var status: some View {
        if let b = model.busy {
            InlineNote(L.f("devices.busy", b), tone: .status(.working), icon: .working)
        } else if let n = model.note {
            InlineNote(n, tone: .secondary, icon: .info, close: { model.dismissNote() }).kitID("status", "devices-connect-status")
        }
        if let e = model.avdError { InlineNote(L.f("devices.avdError", e), tone: .status(.waiting), icon: .info) }
    }

    @ViewBuilder private var list: some View {
        if model.snap.isLoading || (model.snap.value == nil && model.snap.error == nil) {
            ShimmerRows(count: 4).frame(height: Size.row * 5)
        } else if let e = model.snap.error {
            DevicesLoadFailed(message: L.s(e.key) + " " + e.detail) { Task { await model.reload() } }
        } else if model.rows.isEmpty {
            empty
        } else {
            filtered
        }
    }

    private var empty: some View {
        let noAdb = model.adbVersion == nil
        return EmptyState(.device, title: L.s(noAdb ? "devices.noAdbTitle" : "devices.emptyTitle"), message: L.s(noAdb ? "devices.noAdbBody" : "devices.emptyBody")) {
            HStack(spacing: Space.md) {
                if model.caps.hasDevices { KitButton(L.s("devices.pairAdb"), icon: .wifi, id: "devices-pair-adb") { model.addOpen = true } }
                if model.onConnectPhone != nil { connectPhone(primary: true, id: "devices-empty-connect-phone") }
            }
        }
        .frame(maxWidth: .infinity)
        .kitID("empty", "devices-empty")
    }

    private var filtered: some View {
        let counts = model.filterCounts
        let shown = model.shownRows
        return VStack(alignment: .leading, spacing: Space.md) {
            Segmented(DevicesFilter.visible(counts).map { ($0, "\(L.s("devices.filter.\($0.rawValue)")) \(counts[$0] ?? 0)") }, selection: $model.filter, label: L.s("devices.filter.label"), id: "devices-filter")
            if shown.isEmpty {
                InlineNote(L.s("devices.noneInGroup"), icon: .device).kitID("status", "devices-none")
            } else {
                Card(spacing: 0) {
                    HStack(spacing: Space.md) {
                        KitToggle(L.f("devices.count", shown.count, model.selectedCount), isOn: Binding(get: { model.allSelected }, set: { _ in model.toggleAll() }))
                        Spacer(minLength: 0)
                        if !embedded { KitButton(L.s("m5.install.button"), icon: .importFile, disabled: model.installTargets.isEmpty, id: "devices-install") { Task { await model.startInstall() } } }
                    }
                    .frame(height: Size.row)
                    .padding(.horizontal, Space.md)
                    Hairline()
                    ForEach(shown) { r in DeviceRowView(model: model, row: r) }
                }
                .kitID("list", "devices")
            }
        }
    }
}

struct DevicesLoadFailed: View {
    let message: String
    let retry: () -> Void

    var body: some View {
        Banner(.error, title: L.s("devices.loadFailed"), tone: .status(.error), content: {
            KitText(message, .small, tone: .secondary, lines: 3)
        }, actions: {
            KitButton(L.s("devices.retry"), icon: .refresh, id: "devices-retry", action: retry)
        })
        .kitID("status", "devices-error")
    }
}
