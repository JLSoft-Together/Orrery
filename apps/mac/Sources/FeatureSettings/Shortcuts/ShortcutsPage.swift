import SwiftUI
import OrreryBridge
import OrreryUI

struct ShortcutsPage: View {
    @Bindable var model: SettingsModel

    @ViewBuilder
    private func commandHint(_ id: CommandId) -> some View {
        if let shortcut = id.shortcut { KeyHint(shortcut) }
    }

    var body: some View {
        let shortcuts = model.shortcuts
        SetGroup(L.s("set.general.app")) {
            PrefFlagRow(model: model, id: "keyHints")
            SettingsRow(L.s("settings.help.shortcuts"), detail: L.s("settings.help.shortcuts.detail")) {
                KitButton(L.s("settings.help.open"), icon: .keyboard, id: "settings-help-shortcuts") { model.open(.shortcuts) }
            }
            .settingsFlash(model.flash == "shortcutSheet")
        }
        SetGroup(L.s("set2.group.rebind")) {
            HStack(spacing: Space.md) {
                KitText(L.s("shortcutsV109.hint"), .small, tone: .tertiary, lines: 2).frame(maxWidth: .infinity, alignment: .leading)
                if shortcuts.anyChanged {
                    KitButton(L.s("shortcutsV109.resetAll"), icon: .undo, id: "shortcuts-reset-all") { shortcuts.resetAll() }
                }
            }
            .padding(.vertical, Space.md)
            ShortcutRows(shortcuts: shortcuts, flash: model.flash == "shortcuts")
        }
        SetGroup(L.s("settings.shortcuts.local")) {
            SettingsRow(L.s("settings.help.palette"), detail: L.s("settings.help.palette.detail")) { commandHint(.palette) }
            SettingsRow(L.s("settings.help.jump"), detail: L.s("settings.help.jump.detail")) { commandHint(.jump) }
            SettingsRow(L.s("settings.help.needsYou"), detail: L.s("settings.help.needsYou.detail")) { commandHint(.needsYou) }
            SettingsRow(L.s("settings.shortcuts.model")) { KeyHint(Shortcut("m", .option)) }
            SettingsRow(L.s("settings.shortcuts.commit")) { KeyHint(Shortcut("↩", .command)) }
            SettingsRow(L.s("settings.shortcuts.comment")) { KitText(L.s("settings.shortcuts.comment.keys"), .small, tone: .secondary) }
        }
    }
}

struct ShortcutRows: View {
    @Bindable var shortcuts: ShortcutsModel
    let flash: Bool

    var body: some View {
        ForEach(shortcuts.rows, id: \.id) { r in
            let name = ShortcutsModel.name(r.id)
            VStack(alignment: .leading, spacing: Space.xs) {
                SettingsRow(name) {
                    HStack(spacing: Space.md) {
                        if r.overridden {
                            Chip(L.s("shortcutsV109.changed"), tone: .accent, id: "shortcut-changed-\(r.id)")
                            IconButton(.undo, label: L.f("shortcutsV109.resetRow", name), id: "shortcut-reset-\(r.id)") { shortcuts.reset(r.id) }
                        }
                        ChordButton(
                            id: r.id, name: name, display: r.display, recording: shortcuts.recording == r.id,
                            start: { shortcuts.start(r.id) },
                            capture: { code, mods in shortcuts.capture(r.id, keyCode: code, mods: mods) },
                            stop: { if shortcuts.recording == r.id { shortcuts.stop() } }
                        )
                    }
                }
                if let n = shortcuts.notice, n.id == r.id {
                    KitText(n.text, .caption, tone: .status(.error), lines: 2).padding(.horizontal, Space.md)
                        .kitID("text", "shortcut-error-\(r.id)")
                }
            }
            .settingsFlash(flash)
        }
    }
}
