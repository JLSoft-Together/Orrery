import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

struct DeviceRecordBody: View {
    @Bindable var model: DeviceRecordModel
    let name: String

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            content
            if let n = model.note { InlineNote(n, tone: .status(.error), icon: .error).kitID("status", "device-record-note") }
        }
        .frame(minHeight: DeviceToolLayout.bodyHeight / 2, alignment: .topLeading)
    }

    @ViewBuilder private var content: some View {
        switch model.phase {
        case .idle:
            EmptyState(.camera, title: L.s("devtools.record.idle.title"), message: L.s("devtools.record.idle.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 2)
        case .starting, .stopping:
            ToolLoading(rows: 2, id: "device-record")
        case .recording(let started, let limit):
            HStack(spacing: Space.sm) {
                KitIcon(.live, size: .sm, tone: .status(.working))
                KitText(L.s("devtools.record.recording"), .bodyStrong, tone: .status(.working))
                Text(started, style: .timer).kitFont(.body)
                if limit > 0 { KitText(L.f("devtools.record.limit", DeviceRecordModel.duration(limit)), .small, tone: .tertiary) }
            }
            .accessibilityElement(children: .combine)
            .kitID("status", "device-record-live")
            KitText(L.s("devtools.record.hint"), .caption, tone: .tertiary, lines: 2)
        case .failed(let m):
            ToolFailure(message: m, id: "device-record") { Task { await model.start() } }
        case .stopped(let clip):
            clipView(clip)
        }
    }

    private func clipView(_ clip: RecordClip) -> some View {
        VStack(alignment: .leading, spacing: Space.md) {
            if let d = clip.preview, let img = NSImage(data: d) {
                Image(nsImage: img)
                    .resizable()
                    .scaledToFit()
                    .frame(maxWidth: .infinity, maxHeight: DeviceToolLayout.imageHeight)
                    .accessibilityLabel(L.s("devtools.record.previewAlt"))
                    .kitID("image", "device-record-preview")
            }
            HStack(spacing: Space.md) {
                Chip(DeviceRecordModel.duration(clip.durationMs), tone: .secondary)
                Chip(ToolFormat.bytes(clip.bytes), tone: .secondary)
                if clip.framesFailed > 0 { Chip(L.f("devtools.record.framesFailed", clip.framesFailed), tone: .status(.waiting)) }
            }
            if let saved = clip.savedName {
                HStack(spacing: Space.xs) {
                    KitIcon(.done, size: .sm, tone: .status(.done))
                    KitText(L.f("devtools.record.saved", saved), .small, tone: .status(.done), lines: 2)
                }
                .accessibilityElement(children: .combine)
                .kitID("status", "device-record-saved")
            }
        }
        .kitID("panel", "device-record-clip")
    }
}

struct DeviceRecordFooter: View {
    @Bindable var model: DeviceRecordModel
    let name: String

    var body: some View {
        switch model.phase {
        case .recording:
            Spacer(minLength: Space.md)
            KitButton(L.s("devtools.record.stop"), icon: .stop, variant: .danger, id: "device-record-stop") { Task { await model.stop() } }
            KitButton(L.s("devtools.record.cancel"), icon: .discard, id: "device-record-cancel") { Task { await model.cancel() } }
        case .stopped(let clip):
            KitButton(L.s("devtools.record.discard"), icon: .trash, disabled: model.working, id: "device-record-discard") { Task { await model.discard() } }
            Spacer(minLength: Space.md)
            KitButton(L.s("devtools.record.again"), icon: .live, disabled: model.working, id: "device-record-again") { Task { await model.start() } }
            KitButton(L.s(clip.savedName == nil ? "devtools.record.save" : "devtools.record.saveAgain"), icon: .exportFile, variant: .primary, disabled: model.working, id: "device-record-save") { Task { await model.save(device: name) } }
        case .starting, .stopping:
            Spacer(minLength: Space.md)
        case .idle, .failed:
            Spacer(minLength: Space.md)
            KitButton(L.s("devtools.record.start"), icon: .live, variant: .primary, id: "device-record-start") { Task { await model.start() } }
        }
    }
}
