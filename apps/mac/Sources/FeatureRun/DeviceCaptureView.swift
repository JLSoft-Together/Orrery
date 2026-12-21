import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceCaptureView: View {
    @Bindable var model: DeviceCaptureModel
    let name: String
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.camera, title: ToolTitle.text("deviceTools.capture.button", name), dismiss: dismiss, size: .xl, id: "device-capture") {
            Segmented(modes, selection: $model.mode, label: L.s("devtools.capture.mode"), id: "device-capture-mode")
            switch model.mode {
            case .shot: shot
            case .record: DeviceRecordBody(model: model.record, name: name)
            case .tree: DeviceUiTreeBody(model: model.tree)
            }
        } footer: {
            switch model.mode {
            case .shot: shotFooter
            case .record: DeviceRecordFooter(model: model.record, name: name)
            case .tree: DeviceUiTreeFooter(model: model.tree)
            }
            KitButton(L.s("action.close"), size: .md, key: .cancel, id: "device-capture-close", action: dismiss)
        }
        .task { if case .idle = model.state { await model.load() } }
        .task(id: model.mode) { if model.mode == .tree, case .idle = model.tree.state { await model.tree.load() } }
    }

    private var modes: [(CaptureMode, String)] {
        CaptureMode.allCases.map { ($0, L.s("devtools.capture.mode.\($0.rawValue)")) }
    }

    @ViewBuilder private var shotFooter: some View {
        if let s = model.state.value {
            KitText(L.f("devtools.capture.size", s.width, s.height), .caption, tone: .tertiary)
        }
        Spacer(minLength: Space.md)
        KitButton(L.s(model.copied ? "devtools.capture.copied" : "devtools.capture.copy"), icon: model.copied ? .check : .copy, disabled: model.state.value == nil, id: "device-capture-copy") { model.copy() }
        insertControl
        KitButton(L.s("devtools.capture.refresh"), icon: .refresh, disabled: model.state.isLoading, id: "device-capture-refresh") { Task { await model.load() } }
    }

    @ViewBuilder private var insertControl: some View {
        let targets = model.targets
        if targets.count > 1 {
            Menu {
                ForEach(targets) { t in
                    Button(t.title) { Task { await model.insertPath(into: t, device: name) } }
                }
            } label: {
                HStack(spacing: Space.xs) {
                    KitIcon(.send, size: .sm)
                    KitText(L.s("devtools.capture.insert"), .small)
                }
            }
            .menuStyle(.borderlessButton)
            .fixedSize()
            .disabled(model.state.value == nil)
            .accessibilityLabel(L.s("devtools.capture.insert"))
            .kitID("button", "device-capture-insert")
        } else {
            KitButton(L.s("devtools.capture.insert"), icon: .send, disabled: targets.isEmpty || model.state.value == nil, id: "device-capture-insert") {
                if let t = targets.first { Task { await model.insertPath(into: t, device: name) } }
            }
        }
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
            VStack(alignment: .leading, spacing: Space.md) {
                Image(nsImage: s.image)
                    .resizable()
                    .scaledToFit()
                    .frame(maxWidth: .infinity, maxHeight: DeviceToolLayout.imageHeight)
                    .accessibilityLabel(L.s("devtools.capture.alt"))
                    .kitID("image", "device-capture-image")
                if model.targets.isEmpty {
                    KitText(L.s("devtools.capture.noAgent"), .caption, tone: .tertiary, lines: 2)
                }
                if let i = model.insert {
                    InlineNote(i.text, tone: .status(i.error ? .error : .done), icon: i.error ? .error : .done)
                        .kitID("status", "device-capture-insert-note")
                }
            }
        }
    }
}
