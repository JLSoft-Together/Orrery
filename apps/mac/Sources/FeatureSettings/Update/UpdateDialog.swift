import SwiftUI
import OrreryBridge
import OrreryUI

struct UpdateDialog: View {
    @Bindable var model: UpdateModel
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.down, title: L.s("update.dialogTitle"), dismiss: dismiss, id: "update") {
            switch model.load {
            case .ready(let s): content(s)
            case .failed(let e): ChannelErrorNote(error: e)
            case .idle, .loading: ShimmerRows(count: 3)
            }
        } footer: {
            footer
        }
        .task { await model.refresh() }
    }

    @ViewBuilder private func content(_ s: UpdateSnapshot) -> some View {
        KitText(s.hasRelease ? L.f("upd.available", s.version ?? "-") : L.f("upd.current", s.current), .bodyStrong)
        if let key = s.errorKey { InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed) }
        if s.downloading {
            VStack(alignment: .leading, spacing: Space.xs) {
                if let f = s.fraction {
                    ProgressBar(fraction: f)
                    KitText(L.f("upd.downloadingPct", s.percent ?? 0), .small, tone: .secondary)
                } else {
                    ShimmerRows(count: 1)
                }
            }
        }
        if s.phase == "ready" { InlineNote(L.s("upd.ready"), tone: .secondary, icon: .info) }
        if s.hasRelease {
            KitText(L.s("update.notes").uppercased(), .label, tone: .tertiary)
            ScrollView {
                if s.notes.isEmpty { KitText(L.s("update.noNotes"), .small, tone: .tertiary) } else { KitMarkdown(s.notes, name: "update-notes") }
            }
            .frame(maxHeight: Size.updateNotes)
        }
        if model.confirmQuit {
            ConfirmCard(.shield, title: L.s("upd.quit.title"), message: L.f("upd.quit.message", s.version ?? "-"), confirmTitle: L.s("upd.quit.confirm"), destructive: false, confirm: { Task { await model.confirmInstall() } }, cancel: { model.cancelInstall() })
        }
    }

    @ViewBuilder private var footer: some View {
        let s = model.snapshot
        KitButton(L.s("update.later"), id: "update-later", action: dismiss)
        Spacer()
        if let s {
            switch s.phase {
            case "downloading": KitButton(L.s("upd.cancel"), icon: .stop, id: "update-cancel") { Task { await model.cancel() } }
            case "ready": KitButton(L.s("upd.restart"), icon: .refresh, variant: .primary, disabled: !model.canRestart, id: "update-restart") { model.requestInstall() }
            case "available" where s.pageOnly: KitButton(L.s("upd.openPage"), icon: .globe, variant: .primary, id: "update-open-page") { Task { await model.openPage() } }
            case "available":
                KitButton(L.s("upd.skip"), id: "update-skip") { Task { await model.skip(); dismiss() } }
                KitButton(L.s("upd.download"), icon: .down, variant: .primary, id: "update-download") { Task { await model.download() } }
            default:
                KitButton(L.s(model.checking ? "upd.checking" : "upd.check"), icon: .refresh, disabled: model.checking || s.busy, id: "update-check") { Task { await model.check() } }
            }
        }
    }
}
