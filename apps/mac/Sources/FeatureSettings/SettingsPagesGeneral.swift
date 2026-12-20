import SwiftUI
import OrreryBridge
import OrreryUI

struct GeneralPage: View {
    @Bindable var model: SettingsModel

    private let awakeModes = ["off", "running", "plugged"]

    var body: some View {
        SetGroup(L.s("set.general.app")) {
            SettingsRow(L.s("settings.language"), detail: L.s("settings.language.detail")) {
                Segmented(AppLanguage.allCases.map { ($0, L.s($0.labelKey)) }, selection: $model.language, id: "settings-language")
            }
            .settingsFlash(model.flash == "language")
            PrefChoiceRow(model: model, id: "restore") { L.s("wsRestore.modes.\($0)") }
        }
        SetGroup(L.s("set.general.system")) {
            loginRow.settingsFlash(model.flash == "loginItem")
            awakeRow.settingsFlash(model.flash == "awake")
        }
        StatusLine(store: model.channels)
        SetAdvanced(model: model, page: .general) {
            PrefFlagRow(model: model, id: "tips")
            PrefFlagRow(model: model, id: "bugReportNudge")
        }
    }

    @ViewBuilder private var loginRow: some View {
        let store = model.channels
        if model.loginItem != nil {
            loginControl(model.loginState)
        } else {
            switch store.load("ccm:login-item") {
            case .ready(let v): loginControl(v.bool)
            case .failed(let e):
                SettingsRow(L.s("set.general.login"), detail: L.s("set.general.loginHint")) {
                    KitSwitch(L.s("set.general.login"), id: "settings-login", isOn: .constant(false)).disabled(true)
                }
                ChannelErrorNote(error: e)
            case .idle, .loading:
                SettingsRow(L.s("set.general.login"), detail: L.s("set.general.loginHint")) { ShimmerRows(count: 1) }
            }
        }
    }

    @ViewBuilder private func loginControl(_ on: Bool?) -> some View {
        SettingsRow(L.s("set.general.login"), detail: L.s(on == nil ? "set.general.loginNa" : "set.general.loginHint")) {
            KitSwitch(L.s("set.general.login"), id: "settings-login", isOn: Binding(get: { on ?? false }, set: { v in model.startLogin(v) }))
                .disabled(on == nil || model.channels.busy != nil)
        }
    }

    private var awakeRow: some View {
        let state = model.channels.value("ccm:awake-state")
        let cur = state?["mode"]?.string ?? ""
        let holding = state?["holding"]?.bool == true
        return VStack(alignment: .leading, spacing: 0) {
            SettingsRow(L.s("set.general.awake"), detail: L.s(holding ? "set.general.awakeHolding" : "set.general.awakeHint")) {
                Segmented(awakeModes.map { ($0, L.s("set.general.awake.\($0)")) }, selection: Binding(
                    get: { cur },
                    set: { m in model.channels.start("ccm:awake-mode", [.string(m)], then: .store("ccm:awake-state")) }
                ), id: "settings-awake")
                .disabled(state == nil || model.channels.busy != nil)
            }
            if let e = model.channels.load("ccm:awake-state").error { ChannelErrorNote(error: e) }
        }
    }
}
