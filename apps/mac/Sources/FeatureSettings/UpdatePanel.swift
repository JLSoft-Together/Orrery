import SwiftUI
import OrreryBridge
import OrreryUI

struct UpdatePanel: View {
    @Bindable var model: UpdateModel

    var body: some View {
        switch model.load {
        case .ready(let s): content(s)
        case .failed(let e): ChannelErrorNote(error: e)
        case .idle, .loading: ShimmerRows(count: 2)
        }
    }

    @ViewBuilder private func content(_ s: UpdateSnapshot) -> some View {
        SettingsRow(L.f("upd.current", s.current), detail: checkedText(s)) {
            KitButton(L.s(model.checking || s.phase == "checking" ? "upd.checking" : "upd.check"), icon: .refresh, disabled: model.checking || s.busy) {
                Task { await model.check() }
            }
        }
        status(s)
        if s.hasRelease { release(s) }
        SettingsRow(L.s("upd.autoCheck"), detail: L.s("upd.autoCheckHint")) {
            KitSwitch(L.s("upd.autoCheck"), id: "settings-update-auto", isOn: Binding(get: { s.autoCheck }, set: { v in Task { await model.setAutoCheck(v) } }))
        }
        if !s.canDownload { InlineNote(L.s("upd.devHint"), tone: .tertiary).padding(.vertical, Space.sm) }
        if let e = model.callError { ChannelErrorNote(error: e) }
        if model.confirmQuit { confirm(s) }
    }

    private func checkedText(_ s: UpdateSnapshot) -> String {
        guard let at = s.checkedAt else { return L.s("upd.neverChecked") }
        let date = Date(timeIntervalSince1970: at / 1000)
        return L.f("upd.checkedAt", date.formatted(date: .abbreviated, time: .shortened))
    }

    @ViewBuilder private func status(_ s: UpdateSnapshot) -> some View {
        if let key = s.errorKey {
            InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed).padding(.vertical, Space.sm)
        } else if s.hasRelease, let v = s.version {
            InlineNote(L.f("upd.available", v), tone: .accent, icon: .down).padding(.vertical, Space.sm)
        } else if s.phase == "none" {
            InlineNote(L.s("upd.upToDate"), tone: .status(.done), icon: .done).padding(.vertical, Space.sm)
        }
    }

    @ViewBuilder private func release(_ s: UpdateSnapshot) -> some View {
        let version = s.version ?? "-"
        SettingsRow(L.f("upd.releaseTitle", version), detail: s.assetSize > 0 ? L.f("upd.size", UpdateSnapshot.megabytes(s.assetSize)) : nil) {
            actions(s)
        }
        if s.downloading { progress(s) }
        if s.phase == "ready" || s.phase == "installing" { InlineNote(L.s(s.phase == "ready" ? "upd.ready" : "upd.installing"), tone: .secondary, icon: .info).padding(.vertical, Space.sm) }
        if !s.notes.isEmpty { KitText(s.notes, .small, tone: .secondary, lines: 8).padding(.vertical, Space.sm) }
        InlineNote(L.s("upd.keychain"), tone: .tertiary, icon: .secret).padding(.vertical, Space.sm)
    }

    @ViewBuilder private func actions(_ s: UpdateSnapshot) -> some View {
        HStack(spacing: Space.sm) {
            if s.showFile { KitButton(L.s("upd.showFile"), icon: .folder) { Task { await model.reveal() } } }
            switch s.phase {
            case "downloading":
                KitButton(L.s("upd.cancel"), icon: .stop) { Task { await model.cancel() } }
            case "ready":
                KitButton(L.s("upd.restart"), icon: .refresh, variant: .primary, disabled: !model.canRestart) { model.requestInstall() }
                if s.pageOnly { KitButton(L.s("upd.openPage"), icon: .globe) { Task { await model.openPage() } } }
            case "installing":
                KitButton(L.s("upd.installing"), icon: .working, disabled: true) {}
            default:
                if s.pageOnly {
                    KitButton(L.s("upd.openPage"), icon: .globe, variant: .primary) { Task { await model.openPage() } }
                } else {
                    KitButton(L.s("upd.download"), icon: .down, variant: .primary) { Task { await model.download() } }
                }
                KitButton(L.s("upd.skip")) { Task { await model.skip() } }
            }
        }
    }

    @ViewBuilder private func progress(_ s: UpdateSnapshot) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            if let f = s.fraction {
                ProgressBar(fraction: f)
                KitText(L.f("upd.downloadingPct", s.percent ?? 0), .small, tone: .secondary)
            } else {
                ShimmerRows(count: 1)
                KitText(L.s("upd.downloadingUnknown"), .small, tone: .secondary)
            }
            if s.received > 0 {
                let known = s.total > 0 || s.assetSize > 0
                KitText(known ? L.f("upd.progress", s.megabytesReceived, s.megabytesTotal, s.megabytesPerSecond) : L.f("upd.progressUnknown", s.megabytesReceived, s.megabytesPerSecond), .small, tone: .tertiary)
            }
        }
        .padding(.vertical, Space.sm)
    }

    private func confirm(_ s: UpdateSnapshot) -> some View {
        ConfirmCard(
            .shield,
            title: L.s("upd.quit.title"),
            message: L.f("upd.quit.message", s.version ?? "-"),
            confirmTitle: L.s("upd.quit.confirm"),
            destructive: false,
            confirm: { Task { await model.confirmInstall() } },
            cancel: { model.cancelInstall() }
        )
        .padding(.vertical, Space.md)
    }
}
