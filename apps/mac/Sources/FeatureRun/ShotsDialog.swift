import AppKit
import SwiftUI
import OrreryBridge
import OrreryUI

struct ShotsDialog: View {
    static let preview: CGFloat = 260
    @Bindable var model: ShotsModel
    let actions: RunActions
    let dismiss: () -> Void

    var body: some View {
        ZStack {
            DialogCard(.emulator, title: L.s("run.shots.title"), dismiss: close, size: .lg, id: "run-shots") {
                Segmented(ShotVariant.allCases.map { ($0, L.s("run.shots.\($0.rawValue)")) }, selection: $model.variant, disabled: model.running ? Set(ShotVariant.allCases.filter { $0 != model.variant }) : [], label: L.s("run.shots.title"))
                KitText(RunText.t("run.shots.hint", ["max": "\(ShotsModel.maxDevices)"]), .caption, tone: .tertiary, lines: 3)
                if !actions.canPaste() { KitText(L.s("run.shots.noAgent"), .caption, tone: .tertiary) }
                content
                if let image = shownImage {
                    Image(nsImage: image).resizable().scaledToFit().frame(maxWidth: .infinity, maxHeight: Self.preview)
                        .accessibilityLabel(L.s("run.shots.view"))
                }
                if let n = model.note { InlineNote(n, tone: .status(.waiting), icon: .info) }
            } footer: {
                KitButton(L.s("run.shots.reload"), icon: .refresh, disabled: model.running) { Task { await model.load() } }
                Spacer(minLength: 0)
                if model.buildName != nil {
                    KitButton(L.s("run.shots.build.button"), icon: .tool, size: .md, disabled: !model.ready) { model.askBuild() }
                }
                KitButton(L.s("run.shots.capture"), icon: .emulator, variant: .primary, size: .md, disabled: !model.ready) { Task { await model.capture() } }
            }
            if let ask = model.ask { confirm(ask) }
        }
    }

    private var shownImage: NSImage? {
        let id = model.shown ?? model.devices.value?.map(\.id).first { model.path($0) != nil }
        return id.flatMap(model.path).flatMap { NSImage(contentsOfFile: $0) }
    }

    private func close() {
        model.close()
        dismiss()
    }

    private func confirm(_ ask: ShotAsk) -> some View {
        let variant = L.s("run.shots.\(model.variant.rawValue)")
        let card: (title: String, message: String, ok: String) = switch ask {
        case .capture(let ids):
            (RunText.t("run.shots.confirmTitle", ["count": "\(ids.count)"]), RunText.t("run.shots.confirmBody", ["variant": variant]), L.s("run.shots.capture"))
        case .build(let ids):
            (RunText.t("run.shots.build.title", ["count": "\(ids.count)"]),
             RunText.t("run.shots.build.body", ["config": model.buildName ?? "", "devices": ids.map(model.name).joined(separator: ", ")])
                + (model.variant == .current ? "" : " " + RunText.t("run.shots.confirmBody", ["variant": variant])),
             L.s("run.shots.build.ok"))
        }
        return ConfirmCard(.emulator, title: card.title, message: card.message, confirmTitle: card.ok, destructive: false, confirm: { Task { await model.confirm() } }, cancel: { model.ask = nil })
    }

    @ViewBuilder private var content: some View {
        switch model.devices {
        case .idle, .loading:
            ShimmerRows(count: 3).frame(height: Size.row * 3)
        case .failed(let e):
            RunToolFailure(error: e) { Task { await model.load() } }
        case .ready(let devices):
            if devices.isEmpty {
                EmptyState(.emulator, title: L.s("run.shots.emptyTitle"), message: L.s("run.shots.emptyBody"))
            } else {
                VStack(alignment: .leading, spacing: Space.xxs) {
                    ForEach(devices) { row($0) }
                }
            }
        }
    }

    private func row(_ d: RunDevice) -> some View {
        let on = model.selected.contains(d.id)
        return HStack(spacing: Space.sm) {
            Button { model.toggle(d.id) } label: {
                KitIcon(on ? .checkOn : .checkOff, size: .lg, tone: on ? .accent : .tertiary)
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .kitFocusable(!model.running, outline: KitShape.tag) { model.toggle(d.id) }
            .disabled(model.running)
            .accessibilityLabel(d.name)
            .accessibilityAddTraits(on ? .isSelected : [])
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(d.name, .small)
                KitText(detail(d.id), .caption, tone: .tertiary, lines: 2, truncation: .middle)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            status(d.id)
            if let path = model.path(d.id) {
                KitMenuButton(L.s("run.shots.more"), icon: .more, entries: [
                    MenuEntry(id: "shot-view", title: L.s("run.shots.view"), icon: .file) { model.shown = d.id },
                    MenuEntry(id: "shot-copy", title: L.s("devtools.capture.copy"), icon: .copy) { model.copy(d.id) },
                    MenuEntry(id: "shot-agent", title: L.s("run.shots.agent"), icon: .send, disabled: !actions.canPaste()) {
                        close()
                        actions.paste(ShotStore.insertText(path))
                    },
                ])
            }
        }
        .padding(.vertical, Space.xxs)
        .accessibilityElement(children: .contain)
    }

    private func detail(_ id: String) -> String {
        switch model.shots[id] {
        case .failed(let e): e
        case .done(let url): url.path
        case nil: id
        }
    }

    @ViewBuilder private func status(_ id: String) -> some View {
        if model.stuck.contains(id) {
            Tag(L.s("run.shots.restoreFailed"), tone: .status(.error))
        } else if model.running, let busy = busyText(id) {
            Tag(busy, tone: .status(.working))
        } else if model.running, model.selected.contains(id), model.shots[id] == nil {
            Tag(L.s("run.shots.waiting"))
        } else if case .done = model.shots[id] {
            Tag(L.s("run.shots.done"), tone: .status(.done))
        } else if case .failed = model.shots[id] {
            Tag(L.s("run.shots.failed"), tone: .status(.error))
        }
    }

    private func busyText(_ id: String) -> String? {
        guard model.selected.contains(id) else { return nil }
        switch model.busy {
        case .building: return L.s("run.shots.build.building")
        case .installing(id): return L.s("run.shots.build.busy")
        case .opening: return L.s("run.shots.build.opening")
        case .capturing(id): return L.s("run.shots.busy")
        default: return nil
        }
    }
}
