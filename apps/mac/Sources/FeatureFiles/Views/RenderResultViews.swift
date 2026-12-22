import SwiftUI
import OrreryBridge
import OrreryUI

struct RenderOptionsBar: View {
    let model: RenderPreviewModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            HStack(spacing: Space.md) {
                KitMenuButton(deviceName(model.options.device), icon: .phone, entries: PreviewDevice.all.map { device in
                    MenuEntry(id: device.id, title: deviceName(device), icon: .phone, checked: device == model.options.device) {
                        change { $0.device = device }
                    }
                })
                Spacer(minLength: 0)
                IconButton(.refresh, label: L.s("m15.rerender"), id: "render-again") { Task { await model.retry() } }
            }
            HStack(spacing: Space.md) {
                Segmented(
                    [(false, L.s("m15.theme.light")), (true, L.s("m15.theme.dark"))],
                    selection: Binding(get: { model.options.night }, set: { night in change { $0.night = night } }),
                    label: L.s("m15.theme")
                )
                if model.kind == .layout {
                    KitMenuButton(localeName(model.options.locale), icon: .globe, entries: PreviewDevice.locales.map { locale in
                        MenuEntry(id: "locale-\(locale)", title: localeName(locale), icon: .globe, checked: locale == model.options.locale) {
                            change { $0.locale = locale }
                        }
                    })
                }
                Spacer(minLength: 0)
            }
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.sm)
        .hairline(.bottom)
    }

    private func change(_ edit: (inout RenderOptions) -> Void) {
        var next = model.options
        edit(&next)
        Task { await model.set(next) }
    }

    private func deviceName(_ d: PreviewDevice) -> String {
        "\(L.s("m15.device.\(d.id)")) \(d.width)x\(d.height)"
    }

    private func localeName(_ code: String) -> String {
        code.isEmpty ? L.s("m15.locale.default") : code
    }
}

struct RenderResultView: View {
    let model: RenderPreviewModel

    var body: some View {
        VStack(spacing: 0) {
            if let shot = model.image {
                Image(decorative: shot.image, scale: 1)
                    .resizable()
                    .interpolation(.high)
                    .aspectRatio(contentMode: .fit)
                    .padding(Space.xl)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .accessibilityElement()
                    .accessibilityLabel(L.s("m15.image"))
            }
            if let result = model.result {
                ScrollView {
                    VStack(alignment: .leading, spacing: Space.sm) {
                        KitText(L.f("m15.result", result.width, result.height, result.millis), .caption, tone: .tertiary)
                        ForEach(result.swatches) { swatch in
                            HStack(spacing: Space.md) {
                                if let c = swatch.rgba {
                                    RoundedRectangle(cornerRadius: Space.xs)
                                        .fill(Color(.sRGB, red: c.r, green: c.g, blue: c.b, opacity: c.a))
                                        .frame(width: Size.control, height: Size.control)
                                        .accessibilityHidden(true)
                                }
                                KitText("\(swatch.state) \(swatch.color)", .small, lines: 2)
                            }
                        }
                        ForEach(result.flags, id: \.self) { flag in
                            InlineNote(L.s("m15.flag.\(flag)"), tone: .status(.waiting), icon: .info)
                        }
                        ForEach(result.notes) { note in
                            InlineNote(note.message, tone: tone(note.severity), icon: icon(note.severity))
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(Space.lg)
                }
                .frame(maxHeight: model.image == nil ? .infinity : Size.field * 3)
            }
        }
        .kitSurface(.sunken)
    }

    private func tone(_ severity: String) -> Tone {
        switch severity {
        case "error": .status(.error)
        case "warning": .status(.waiting)
        default: .secondary
        }
    }

    private func icon(_ severity: String) -> Icon {
        switch severity {
        case "error": .error
        case "warning": .mcpMissing
        default: .info
        }
    }
}

struct ImageFileView: View {
    let path: String
    let root: String
    @State private var outcome: PreviewImage.FileOutcome?

    init(path: String, root: String, preset: PreviewImage.FileOutcome? = nil) {
        self.path = path
        self.root = root
        _outcome = State(initialValue: preset)
    }

    var body: some View {
        content
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .task(id: path) {
                let loaded = await PreviewImage.file(path, root: root)
                guard !Task.isCancelled else { return }
                outcome = loaded
            }
    }

    @ViewBuilder private var content: some View {
        switch outcome {
        case nil:
            Shimmer(width: Size.field * 4, height: Size.field * 4).accessibilityLabel(L.s("state.loading"))
        case .ready(let shot):
            VStack(spacing: Space.md) {
                Image(decorative: shot.image, scale: 1)
                    .resizable()
                    .aspectRatio(contentMode: .fit)
                    .frame(maxWidth: CGFloat(shot.width), maxHeight: CGFloat(shot.height))
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .accessibilityElement()
                    .accessibilityLabel((path as NSString).lastPathComponent)
                KitText(L.f("m15.image.info", shot.width, shot.height, FilesView.bytes(shot.bytes)), .caption, tone: .tertiary)
                if path.lowercased().hasSuffix(".9.png") {
                    InlineNote(L.s("m15.image.ninePatch"), tone: .secondary, icon: .info)
                }
            }
            .padding(Space.xl)
            .kitSurface(.sunken)
        case .tooLarge:
            EmptyState(.binary, title: L.s("files.tooLarge"), message: L.s("m15.image.tooLarge"))
        case .outside:
            EmptyState(.shield, title: L.s("m15.outside.title"), message: L.s("m15.outside.message"))
        case .failed:
            EmptyState(.error, title: L.s("m15.err.title"), message: L.s("m15.err.image"))
        }
    }
}
