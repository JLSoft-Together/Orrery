import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceCaptureView: View {
    @Bindable var model: DeviceCaptureModel
    let name: String
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.camera, title: ToolTitle.text("deviceTools.capture.button", name), dismiss: dismiss, size: .xl, id: "device-capture") {
            shot
        } footer: {
            if let s = model.state.value {
                KitText(L.f("devtools.capture.size", s.width, s.height), .caption, tone: .tertiary)
            }
            Spacer(minLength: Space.md)
            KitButton(L.s(model.copied ? "devtools.capture.copied" : "devtools.capture.copy"), icon: model.copied ? .check : .copy, disabled: model.state.value == nil, id: "device-capture-copy") { model.copy() }
            KitButton(L.s("devtools.capture.refresh"), icon: .refresh, disabled: model.state.isLoading, id: "device-capture-refresh") { Task { await model.load() } }
            KitButton(L.s("action.close"), size: .md, key: .cancel, id: "device-capture-close", action: dismiss)
        }
        .task { if case .idle = model.state { await model.load() } }
    }

    @ViewBuilder private var shot: some View {
        switch model.state {
        case .idle, .loading:
            Shimmer(width: 220, height: DeviceToolLayout.imageHeight)
                .frame(maxWidth: .infinity, minHeight: DeviceToolLayout.imageHeight)
                .accessibilityLabel(L.s("devtools.loading"))
                .kitID("status", "device-capture-loading")
        case .failed(let message):
            ToolFailure(message: message, id: "device-capture") { Task { await model.load() } }
        case .ready(let s):
            Image(nsImage: s.image)
                .resizable()
                .scaledToFit()
                .frame(maxWidth: .infinity, maxHeight: DeviceToolLayout.imageHeight)
                .accessibilityLabel(L.s("devtools.capture.alt"))
                .kitID("image", "device-capture-image")
        }
    }
}
