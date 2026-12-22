import SwiftUI
import OrreryBridge
import OrreryUI

struct AboutPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        let about = model.about
        SetGroup(L.s("settings.about")) {
            SettingsRow("Orrery", detail: L.s("settings.about.detail")) {
                KitText(L.f("settings.about.version", about.version, about.build), .mono, tone: .secondary)
            }
            .settingsFlash(model.flash == "version")
            SettingsRow(L.s("settings.about.system")) { KitText(about.system, .small, tone: .secondary) }
            SettingsRow(L.s("whatsNew.title"), detail: L.f("whatsNew.openHint", about.version)) {
                KitButton(L.s("whatsNew.open"), icon: .star, id: "settings-help-whats-new") { model.open(.whatsNew) }
            }
            .settingsFlash(model.flash == "whatsNew")
        }
        SetGroup(L.s("set.about.update")) {
            UpdatePanel(model: model.update)
                .settingsFlash(model.flash == "update")
        }
        SetGroup(L.s("set.page.data")) {
            DataSection(model: model)
        }
        SetGroup(L.s("m11.access.title")) {
            FileAccessRows(model: model)
        }
        SetGroup(L.s("m11.bug.group")) {
            BugReportRows(model: model)
        }
        StatusLine(store: model.channels)
        SetAdvanced(model: model, page: .about) {
            SettingsRow(L.s("settings.licenses")) { EmptyView() }
            KitText(L.s("settings.licenses.list"), .small, tone: .tertiary, lines: 6)
                .padding(.bottom, Space.md)
                .settingsFlash(model.flash == "licenses")
            if NativeRoutes.gateOpen { ForceWebCard(model: model) }
        }
    }
}
