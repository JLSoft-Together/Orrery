import SwiftUI
import OrreryBridge
import OrreryUI

struct AboutPage: View {
    let about: AboutInfo
    let flash: String?
    let open: (SettingsDialog) -> Void

    var body: some View {
        SectionLabel(L.s("settings.about"))
        SettingsRow("Orrery", detail: L.s("settings.about.detail")) {
            KitText(L.f("settings.about.version", about.version, about.build), .mono, tone: .secondary)
        }
        .settingsFlash(flash == "version")
        SettingsRow(L.s("settings.about.system")) { KitText(about.system, .small, tone: .secondary) }
        SectionLabel(L.s("settings.help"))
        SettingsRow(L.s("settings.help.shortcuts"), detail: L.s("settings.help.shortcuts.detail")) {
            KitButton(L.s("settings.help.open"), icon: .keyboard, id: "settings-help-shortcuts") { open(.shortcuts) }
        }
        SettingsRow(L.s("whatsNew.title"), detail: L.f("whatsNew.openHint", about.version)) {
            KitButton(L.s("whatsNew.open"), icon: .star, id: "settings-help-whats-new") { open(.whatsNew) }
        }
        SettingsRow(L.s("update.dialogTitle"), detail: L.f("upd.current", about.version)) {
            KitButton(L.s("upd.check"), icon: .refresh, id: "settings-help-update") { open(.update) }
        }
        SettingsRow(L.s("settings.help.palette"), detail: L.s("settings.help.palette.detail")) { KeyHint(Shortcut("k", .command)) }
        SettingsRow(L.s("settings.help.jump"), detail: L.s("settings.help.jump.detail")) { KeyHint(Shortcut("j", .command)) }
        SettingsRow(L.s("settings.help.needsYou"), detail: L.s("settings.help.needsYou.detail")) { KeyHint(Shortcut("i", .command)) }
        SectionLabel(L.s("settings.licenses"))
        KitText(L.s("settings.licenses.list"), .small, tone: .tertiary, lines: 6)
            .padding(.vertical, Space.md)
    }
}
