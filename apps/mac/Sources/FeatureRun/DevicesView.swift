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
                if model.onConnectPhone != nil {
                    KitButton(L.s("devices.connectPhone"), icon: .device, disabled: !model.available, id: "devices-header-connect-phone") { model.onConnectPhone?() }
                }
                DeviceMenuButton()
                KitButton(L.s("devices.add"), icon: .plus, disabled: !model.available) { model.addOpen.toggle() }
                IconButton(.refresh, label: L.s("devices.reload")) { Task { await model.reload() } }
            }
            if model.unavailable != nil {
                DevicesPanel(model: model)
            } else {
                ScrollView(.vertical) {
                    DevicesPanel(model: model).padding(Space.xxl)
                }
            }
        }
        .elevation(.raised, surface: .surface)
        .overlay { if let flow = model.install { DeviceInstallDialog(model: model, flow: flow) } }
        .task {
            model.listen()
            await model.reload()
        }
        .onDisappear { model.unlisten() }
    }
}

struct DeviceMenuButton: View {
    @State private var menu = DeviceMenuModel()
    @State private var open = false

    var body: some View {
        IconButton(.openPane, label: L.s("devices.menu.open"), id: "devices-browser-menu") { open.toggle() }
            .popover(isPresented: $open, arrowEdge: .bottom) {
                DeviceMenuView(model: menu) { open = false }
            }
    }
}
