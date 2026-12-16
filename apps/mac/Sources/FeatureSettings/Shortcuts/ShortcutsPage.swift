import SwiftUI
import OrreryBridge
import OrreryUI

struct ShortcutsPage: View {
    @Bindable var shortcuts: ShortcutsModel
    let flash: Bool

    var body: some View {
        HStack(spacing: Space.md) {
            InlineNote(L.s("shortcutsV109.hint"), tone: .tertiary).frame(maxWidth: .infinity, alignment: .leading)
            if shortcuts.anyChanged {
                KitButton(L.s("shortcutsV109.resetAll"), icon: .undo, id: "shortcuts-reset-all") { shortcuts.resetAll() }
            }
        }
        .padding(.vertical, Space.sm)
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
        SectionLabel(L.s("settings.shortcuts.local"))
        SettingsRow(L.s("settings.shortcuts.model")) { KeyHint(Shortcut("m", .option)) }
        SettingsRow(L.s("settings.shortcuts.commit")) { KeyHint(Shortcut("↩", .command)) }
        SettingsRow(L.s("settings.shortcuts.comment")) { KitText(L.s("settings.shortcuts.comment.keys"), .small, tone: .secondary) }
    }
}
