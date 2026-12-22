import SwiftUI
import OrreryBridge
import OrreryUI

struct FlutterPreviewPane: View {
    let model: FlutterPreviewModel
    let path: String

    var body: some View {
        FlutterPreviewContent(model: model, path: path)
            .task(id: path) { await model.load(path) }
    }
}

struct FlutterPreviewContent: View {
    let model: FlutterPreviewModel
    let path: String

    var body: some View {
        content
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .overlay {
                if model.askStart {
                    ConfirmCard(
                        .run, title: L.s("m15.flutter.confirm.title"),
                        message: L.f("m15.flutter.confirm.message", model.device?.name ?? ""),
                        confirmTitle: L.s("m15.flutter.start"), destructive: false,
                        confirm: { Task { await model.start() } }, cancel: { model.askStart = false }
                    )
                }
            }
            .accessibilityElement(children: .contain)
            .accessibilityLabel(L.s("m15.flutter.title"))
    }

    @ViewBuilder private var content: some View {
        switch model.phase {
        case .loading:
            ShimmerRows().padding(Space.xl)
        case .notFlutter:
            EmptyState(.file, title: L.s("m15.flutter.title"), message: L.s("m15.flutter.notFlutter"))
        case .failed(let code):
            EmptyState(.error, title: L.s("m15.err.title"), message: L.s(code == "timeout" ? "m15.flutter.err.timeout" : "m15.flutter.err.scan")) { rescan }
        case .ready:
            VStack(spacing: 0) {
                controls
                list
                if !model.log.isEmpty { output }
            }
        }
    }

    private var rescan: some View {
        KitButton(L.s("m15.flutter.rescan"), icon: .refresh, variant: .ghost, id: "fwp-rescan") { Task { await model.load(path) } }
    }

    private var controls: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            HStack(spacing: Space.md) {
                KitMenuButton(model.device?.name ?? L.s("m15.flutter.noDevice"), icon: .phone, disabled: model.devices.isEmpty || model.isLive, entries: model.devices.map { d in
                    MenuEntry(id: d.id, title: d.name, icon: .phone, checked: d.id == model.deviceId) { model.deviceId = d.id }
                })
                Spacer(minLength: 0)
                rescan
            }
            HStack(spacing: Space.md) {
                if model.isLive {
                    KitButton(L.s("m15.flutter.stop"), icon: .stop, id: "fwp-stop") { Task { await model.stop() } }
                } else {
                    KitButton(L.s("m15.flutter.start"), icon: .run, variant: .primary, disabled: !model.canStart, id: "fwp-start") { model.askStart = true }
                }
                status
                Spacer(minLength: 0)
            }
            if let code = model.errorCode {
                InlineNote(L.f("m15.flutter.err.run", code), tone: .status(.error), icon: .error)
            }
            KitText(L.s("m15.flutter.hint"), .caption, tone: .tertiary, lines: 3)
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.sm)
        .hairline(.bottom)
    }

    @ViewBuilder private var status: some View {
        switch model.state {
        case "idle": EmptyView()
        case "starting": Chip(model.progress ?? L.s("m15.flutter.state.starting"), icon: .working, tone: .status(.working))
        case "failed": Chip(L.s("m15.flutter.state.failed"), icon: .error, tone: .status(.error))
        case "stopped": Chip(L.s("m15.flutter.state.stopped"), icon: .idle, tone: .secondary)
        default: Chip(model.progress ?? L.s("m15.flutter.state.running"), icon: .check, tone: .status(.done))
        }
    }

    @ViewBuilder private var list: some View {
        if model.entries.isEmpty {
            EmptyState(.file, title: L.s("m15.flutter.empty.title"), message: L.s("m15.flutter.empty.message"))
                .frame(maxHeight: .infinity)
        } else {
            KitBigList(model.ordered(path), name: "files-flutter", spacing: Space.xxs) { entry in
                HStack(spacing: Space.md) {
                    VStack(alignment: .leading, spacing: Space.xxs) {
                        KitText(entry.title, .smallStrong)
                        KitText(entry.skipped ?? "\(entry.file):\(entry.line)", .caption, tone: .tertiary, truncation: .middle)
                    }
                    Spacer(minLength: Space.md)
                    if model.current == entry.id {
                        Chip(L.s("m15.flutter.showing"), icon: .check, tone: .status(.done))
                    } else if entry.skipped == nil, model.isLive {
                        KitButton(L.s("m15.flutter.show"), variant: .ghost, disabled: model.state == "starting", id: "fwp-show-\(entry.id)") { Task { await model.show(entry.id) } }
                    }
                }
                .padding(.horizontal, Space.md)
                .padding(.vertical, Space.xs)
            }
            .padding(Space.sm)
        }
    }

    private var output: some View {
        ScrollView {
            KitText(model.log.joined(separator: "\n"), .caption, tone: .secondary, lines: nil)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(Space.md)
        }
        .defaultScrollAnchor(.bottom)
        .frame(maxHeight: Size.field * 3)
        .kitSurface(.sunken)
    }
}
