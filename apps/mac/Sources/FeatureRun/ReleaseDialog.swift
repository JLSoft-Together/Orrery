import SwiftUI
import OrreryBridge
import OrreryUI

struct ReleaseCheckDialog: View {
    let model: ReleaseCheckModel
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.shield, title: HostL10n.t("releaseCheck.title"), dismiss: dismiss, size: .lg, id: "run-release-check") {
            KitText(HostL10n.t("releaseCheck.note"), .caption, tone: .tertiary, lines: 2)
            switch model.apps {
            case .idle, .loading:
                ShimmerRows(count: 6).frame(height: Size.runLog)
            case .failed(let e):
                RunDialogScroll { InlineNote("\(L.s(e.key)) \(e.detail)", tone: .status(.error), icon: .error) }
            case .ready(let apps):
                if !apps.isEmpty {
                    HStack(spacing: Space.md) {
                        ForEach([RunInfo.Look.ok, .warn, .fail, .unknown], id: \.icon) { look in
                            Chip("\(model.count(look))", icon: look.icon, tone: look.tone)
                        }
                    }
                }
                RunDialogScroll {
                    ForEach(apps) { app in
                        SectionLabel("\(app.name) (\(app.dir))")
                        ForEach(app.rows) { RunInfoRow($0) }
                    }
                }
            }
            if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
        } footer: {
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
            KitButton(HostL10n.t("releaseCheck.rerun"), icon: .refresh, variant: .primary, size: .md, disabled: model.apps.isLoading) { Task { await model.run() } }
        }
    }
}

struct ReleaseBuildDialog: View {
    @Bindable var model: ReleaseBuildModel
    let dismiss: () -> Void

    var body: some View {
        ZStack {
            DialogCard(.run, title: L.s("m5.rel.title"), dismiss: dismiss, size: .lg, id: "run-release") {
                content
                if model.starting || model.sessionId != nil {
                    InlineNote(L.f("m5.rel.state", model.state ?? "") + " " + model.lastLine, tone: .status(.working), icon: .working)
                } else if let s = model.state {
                    InlineNote(L.f("m5.rel.state", s), icon: .info)
                }
                if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
                if let i = model.info { InlineNote(i, icon: .info) }
            } footer: {
                KitButton(L.s("m5.rel.recheck"), icon: .refresh, disabled: model.apps.isLoading) { Task { await model.load() } }
                Spacer(minLength: 0)
                KitButton(L.s("action.close"), size: .md, action: dismiss)
                KitButton(L.s("m5.rel.aab"), size: .md, disabled: !model.canBuild) { model.request("aab") }
                KitButton(L.s("m5.rel.apk"), icon: .run, variant: .primary, size: .md, disabled: !model.canBuild) { model.request("apk") }
            }
            if let artifact = model.pending, let app = model.app {
                ConfirmCard(
                    .run, title: L.f("m5.rel.confirmTitle", artifact.uppercased(), app.name), message: L.f("m5.rel.confirmBody", model.variant, app.version),
                    confirmTitle: L.s("m5.rel.build"), destructive: false,
                    confirm: { Task { await model.confirm() } }, cancel: { model.pending = nil }
                )
            }
            if let built = model.sendPending, let app = model.app {
                ConfirmCard(
                    .send, title: RunText.t("release.sendTitle", ["name": built.name]), message: RunText.t("release.sendBody", ["version": app.version]),
                    confirmTitle: L.s("release.send"), destructive: false,
                    confirm: { Task { await model.send() } }, cancel: { model.sendPending = nil }
                )
            }
        }
    }

    @ViewBuilder private var content: some View {
        switch model.apps {
        case .idle, .loading:
            ShimmerRows(count: 6).frame(height: Size.runLog)
        case .failed(let e):
            RunDialogScroll { InlineNote(e.detail.isEmpty ? L.s(e.key) : e.detail, tone: .status(.error), icon: .error) }
        case .ready(let apps):
            if apps.count > 1 {
                Segmented(apps.enumerated().map { ($0.offset, $0.element.name) }, selection: Binding(get: { model.appIndex }, set: { model.pickApp($0) }))
            }
            if let app = model.app {
                HStack(spacing: Space.md) {
                    KitText("\(app.name) \(app.version)", .bodyStrong)
                    Chip(L.s(app.green ? "m5.rel.green" : "m5.rel.blocked"), icon: app.green ? .done : .error, tone: .status(app.green ? .done : .error))
                    Spacer(minLength: 0)
                    if app.variants.contains("noAds") {
                        Segmented([("release", L.s("m5.rel.release")), ("noAds", L.s("m5.rel.noAds"))], selection: $model.variant)
                    }
                }
                RunDialogScroll {
                    ForEach(app.checks) { RunInfoRow($0) }
                    if let b = app.built {
                        SectionLabel(L.s("m5.rel.lastBuild"))
                        RunInfoRow(RunInfo(id: b.path, title: b.name, detail: b.path, meta: "\(b.kind.uppercased()) \(b.version) \(b.size.map(BuildFormat.bytes) ?? "")")) {
                            KitButton(L.s("m5.rel.info"), icon: .info) { Task { await model.showInfo() } }
                            KitButton(L.s("release.sendPhone"), icon: .send, disabled: !model.canSend) { model.requestSend() }
                        }
                    }
                }
            } else {
                RunDialogScroll { KitText(L.s("m5.rel.empty"), .small, tone: .tertiary, lines: 3) }
            }
        }
    }
}

struct EmulatorDialog: View {
    let model: EmulatorModel
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.emulator, title: L.s("m5.emu.title"), dismiss: dismiss, size: .md, id: "run-emulators") {
            switch model.items {
            case .idle, .loading:
                ShimmerRows(count: 4).frame(height: Size.runLog)
            case .failed(let e):
                RunDialogScroll { InlineNote("\(L.s(e.key)) \(e.detail)", tone: .status(.error), icon: .error) }
            case .ready(let items):
                RunDialogScroll {
                    if items.isEmpty { KitText(L.s("m5.emu.empty"), .small, tone: .tertiary, lines: 3) }
                    ForEach(items) { item in
                        RunInfoRow(RunInfo(id: item.id, title: item.name, detail: item.id, meta: item.source)) {
                            KitButton(L.s("m5.emu.start"), icon: .run, disabled: model.launching != nil) { Task { await model.launch(item) } }
                        }
                    }
                }
            }
            if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
            if let n = model.note { InlineNote(n, icon: .done) }
        } footer: {
            KitButton(L.s("m5.retry"), icon: .refresh, disabled: model.items.isLoading) { Task { await model.load() } }
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
        }
    }
}
