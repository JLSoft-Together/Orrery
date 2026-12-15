import SwiftUI
import OrreryBridge
import OrreryUI

struct ShortcutsPage: View {
    let entries: [ShortcutEntry]

    var body: some View {
        InlineNote(L.s("settings.shortcuts.note"), tone: .tertiary)
            .padding(.vertical, Space.sm)
        ForEach(entries) { e in
            SettingsRow(L.s(e.command.titleKey)) {
                if let display = e.display {
                    KeyHint(display)
                } else {
                    KitText(L.s("settings.shortcuts.none"), .small, tone: .tertiary)
                }
            }
        }
        SectionLabel(L.s("settings.shortcuts.local"))
        SettingsRow(L.s("settings.shortcuts.model")) { KeyHint(Shortcut("m", .option)) }
        SettingsRow(L.s("settings.shortcuts.commit")) { KeyHint(Shortcut("↩", .command)) }
        SettingsRow(L.s("settings.shortcuts.comment")) { KitText(L.s("settings.shortcuts.comment.keys"), .small, tone: .secondary) }
    }
}

struct AccountsPage: View {
    var body: some View {
        InlineNote(L.s("settings.accounts.note"), tone: .tertiary)
            .padding(.vertical, Space.sm)
        ForEach([Provider.claude, Provider.codex], id: \.self) { p in
            SectionLabel(L.s("settings.accounts.\(p.rawValue)"))
            SettingsRow(L.s("settings.accounts.thisMachine"), detail: L.s("settings.accounts.thisMachine.detail")) {
                KitIcon(Icon.provider(p), size: .lg, tone: p.tone)
            }
            SettingsRow(L.s("settings.accounts.add")) {
                KitButton(L.s("settings.accounts.add"), icon: .plus, disabled: true) {}
                    .help(L.s("settings.accounts.later"))
            }
        }
    }
}

struct HelpPage: View {
    let about: AboutInfo
    let showShortcuts: () -> Void

    var body: some View {
        SectionLabel(L.s("settings.about"))
        SettingsRow("Orrery", detail: L.s("settings.about.detail")) {
            KitText(L.f("settings.about.version", about.version, about.build), .mono, tone: .secondary)
        }
        SettingsRow(L.s("settings.about.system")) { KitText(about.system, .small, tone: .secondary) }
        SectionLabel(L.s("settings.help"))
        SettingsRow(L.s("settings.help.shortcuts"), detail: L.s("settings.help.shortcuts.detail")) {
            KitButton(L.s("settings.help.open"), icon: .keyboard, action: showShortcuts)
        }
        SettingsRow(L.s("settings.help.palette"), detail: L.s("settings.help.palette.detail")) { KeyHint(Shortcut("k", .command)) }
        SettingsRow(L.s("settings.help.jump"), detail: L.s("settings.help.jump.detail")) { KeyHint(Shortcut("j", .command)) }
        SettingsRow(L.s("settings.help.needsYou"), detail: L.s("settings.help.needsYou.detail")) { KeyHint(Shortcut("i", .command)) }
        SectionLabel(L.s("settings.licenses"))
        KitText(L.s("settings.licenses.list"), .small, tone: .tertiary, lines: 6)
            .padding(.vertical, Space.md)
    }
}
