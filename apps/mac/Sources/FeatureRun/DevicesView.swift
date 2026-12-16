import SwiftUI
import OrreryBridge
import OrreryUI

public struct DevicesView: View {
    @Bindable var model: DevicesModel

    public init(model: DevicesModel) {
        self.model = model
    }

    public var body: some View {
        VStack(spacing: 0) {
            PageHeader(.device, title: L.s("devices.title")) {
                Spacer(minLength: Space.md)
                KitButton(L.s("devices.add"), icon: .plus, disabled: !model.available) { model.addOpen.toggle() }
                IconButton(.refresh, label: L.s("devices.reload")) { Task { await model.reload() } }
            }
            content
        }
        .elevation(.raised, surface: .surface)
        .task {
            model.listen()
            await model.reload()
        }
    }

    @ViewBuilder private var content: some View {
        if let e = model.unavailable {
            EmptyState(.device, title: L.s("devices.off.title"), message: L.s(e.key) + (e.detail.isEmpty ? "" : " " + e.detail))
        } else {
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: Space.xl) {
                    KitText(model.adbVersion.map { "adb \($0)" } ?? L.s("devices.noAdb"), .caption, tone: .tertiary)
                    if model.addOpen { DeviceConnectBar(model: model) }
                    if let name = model.pendingWipe {
                        ConfirmCard(.trash, title: L.f("devices.wipeTitle", name), message: L.s("devices.wipeBody"), confirmTitle: L.s("devices.wipe"), confirm: { Task { await model.confirmWipe() } }, cancel: { model.cancelWipe() })
                    }
                    if let b = model.busy {
                        InlineNote(L.f("devices.busy", b), tone: .status(.working), icon: .working)
                    } else if let n = model.note {
                        InlineNote(n, tone: .secondary, icon: .info, close: { model.dismissNote() }).kitID("status", "devices-connect-status")
                    }
                    if let e = model.avdError { InlineNote(L.f("devices.avdError", e), tone: .status(.waiting), icon: .info) }
                    list
                    KitText(L.s("devices.gaps"), .caption, tone: .tertiary, lines: 2)
                }
                .padding(Space.xxl)
            }
        }
    }

    @ViewBuilder private var list: some View {
        if model.snap.isLoading || (model.snap.value == nil && model.snap.error == nil) {
            ShimmerRows(count: 4)
        } else if let e = model.snap.error {
            InlineNote(L.s(e.key) + " " + e.detail, tone: .status(.error), icon: .error)
        } else if model.rows.isEmpty {
            let noAdb = model.adbVersion == nil
            EmptyState(.device, title: L.s(noAdb ? "devices.noAdbTitle" : "devices.emptyTitle"), message: L.s(noAdb ? "devices.noAdbBody" : "devices.emptyBody"))
        } else {
            Card(spacing: 0) {
                HStack(spacing: Space.md) {
                    KitToggle(L.f("devices.count", model.rows.count, model.selectedCount), isOn: Binding(get: { model.allSelected }, set: { _ in model.toggleAll() }))
                    Spacer(minLength: 0)
                }
                .frame(height: Size.row)
                .padding(.horizontal, Space.md)
                Hairline()
                ForEach(model.rows) { r in DeviceRowView(model: model, row: r) }
            }
        }
    }
}
