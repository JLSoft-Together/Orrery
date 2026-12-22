import SwiftUI
import OrreryBridge
import OrreryUI

struct RenderPreviewPane: View {
    let source: @MainActor () -> (@Sendable () -> String)?
    let stamp: String
    let delayed: Bool
    @State private var model: RenderPreviewModel

    init(model: RenderPreviewModel, source: @escaping @MainActor () -> (@Sendable () -> String)?, stamp: String, delayed: Bool = false) {
        self.source = source
        self.stamp = stamp
        self.delayed = delayed
        _model = State(initialValue: model)
    }

    var body: some View {
        RenderPreviewContent(model: model)
            .task(id: stamp) {
                if delayed { await FilesModel.settle() }
                guard !Task.isCancelled, let text = source() else { return }
                let built = await Task.detached(priority: .userInitiated) { text() }.value
                guard !Task.isCancelled else { return }
                await model.show(built)
            }
            .onDisappear { model.close() }
    }
}

struct RenderPreviewContent: View {
    let model: RenderPreviewModel

    var body: some View {
        VStack(spacing: 0) {
            if showsOptions { RenderOptionsBar(model: model) }
            body(for: model.phase)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            if model.renderer.installed || model.removing { footer }
        }
        .overlay {
            if model.askRemove {
                ConfirmCard(
                    .trash, title: L.s("m15.remove.title"),
                    message: L.f("m15.remove.ask", FilesView.bytes(model.renderer.sizeBytes)),
                    confirmTitle: L.s("m15.remove.confirm"),
                    confirm: { Task { await model.remove() } }, cancel: { model.askRemove = false }
                )
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("m15.title"))
    }

    private var showsOptions: Bool {
        switch model.phase {
        case .ready, .rendering, .failed: true
        default: false
        }
    }

    @ViewBuilder private func body(for phase: RenderPhase) -> some View {
        switch phase {
        case .checking:
            placeholder(L.s("m15.checking"))
        case .rendering:
            placeholder(L.s("m15.rendering"))
        case .ready:
            RenderResultView(model: model)
        case .outside:
            EmptyState(.shield, title: L.s("m15.outside.title"), message: L.s("m15.outside.message"))
        case .tooLarge:
            EmptyState(.binary, title: L.s("m15.title"), message: L.s("m15.err.tooLarge"))
        case .unavailable:
            EmptyState(.clash, title: L.s("m15.unavailable.title"), message: L.s("m15.unavailable.message")) { retry }
        case .notInstalled:
            explain(.importFile, L.s("m15.install.title"), [
                L.s("m15.install.what"),
                L.f("m15.install.size", FilesView.bytes(model.renderer.downloadBytes)),
                L.s("m15.install.source"),
                L.s("m15.install.where"),
            ]) {
                KitButton(L.s("m15.install.button"), icon: .importFile, variant: .primary, id: "render-download") { Task { await model.download() } }
            }
        case .confirming:
            explain(.importFile, L.s("m15.install.title"), [L.s("m15.install.confirming")]) { EmptyView() }
        case .downloading(let percent):
            explain(.importFile, L.s("m15.download.title"), [
                L.f("m15.download.percent", percent),
                L.s("m15.download.noCancel"),
            ]) {
                ProgressBar(fraction: Double(percent) / 100)
                if model.stalled {
                    InlineNote(L.s("m15.download.stalled"), tone: .status(.waiting), icon: .waiting)
                    retry
                }
            }
        case .installFailed(let code):
            EmptyState(.error, title: L.s("m15.install.err.title"), message: L.s(RenderRules.installErrorKey(code))) {
                KitButton(L.s("action.retry"), icon: .refresh, id: "render-retry") { Task { await model.retry() } }
            }
        case .javaMissing(let code):
            EmptyState(.clash, title: L.s("m15.java.title"), message: L.s(RenderRules.javaKey(code))) { retry }
        case .denied:
            EmptyState(.shield, title: L.s("m15.denied.title"), message: L.s("m15.denied.message")) {
                KitButton(L.s("m15.denied.allow"), icon: .folder, disabled: model.askingAccess, id: "render-allow") { Task { await model.allowAccess() } }
            }
        case .failed(let code, let detail):
            EmptyState(.error, title: L.s("m15.err.title"), message: L.s(RenderRules.errorKey(code))) {
                if !detail.isEmpty { KitText(detail, .caption, tone: .tertiary, lines: 6) }
                retry
            }
        }
    }

    private var retry: some View {
        KitButton(L.s("action.retry"), icon: .refresh, id: "render-retry") { Task { await model.retry() } }
    }

    private func explain<Extra: View>(_ icon: Icon, _ title: String, _ lines: [String], @ViewBuilder extra: () -> Extra) -> some View {
        VStack(spacing: Space.md) {
            KitIcon(icon, size: .md, tone: .secondary)
            KitText(title, .bodyStrong, lines: 2)
            ForEach(lines, id: \.self) { line in
                KitText(line, .small, tone: .secondary, lines: 4).multilineTextAlignment(.center)
            }
            extra()
        }
        .padding(Space.x4)
        .frame(maxWidth: Dim.Empty.noteMax + Space.x4 * 2)
    }

    private func placeholder(_ label: String) -> some View {
        VStack(spacing: Space.md) {
            GeometryReader { geo in
                let d = model.options.device
                let ratio = CGFloat(d.width) / CGFloat(d.height)
                let height = max(0, min(geo.size.height, geo.size.width / ratio))
                Shimmer(width: height * ratio, height: height)
                    .clipShape(Rectangle())
                    .frame(width: geo.size.width, height: geo.size.height)
            }
            KitText(label, .caption, tone: .tertiary)
        }
        .padding(Space.xl)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(label)
    }

    private var footer: some View {
        HStack(spacing: Space.md) {
            KitText(L.f("m15.installed", FilesView.bytes(model.renderer.sizeBytes)), .caption, tone: .tertiary, lines: 2)
            if let note = model.removeNote {
                InlineNote(L.s(note), tone: .status(.waiting), icon: .info)
            }
            Spacer(minLength: Space.md)
            KitButton(L.s("m15.remove.button"), icon: .trash, variant: .ghost, disabled: model.removing, id: "render-remove") { model.askRemove = true }
        }
        .padding(.horizontal, Space.lg)
        .padding(.vertical, Space.sm)
        .hairline(.top)
    }
}
