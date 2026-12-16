import SwiftUI
import OrreryBridge
import OrreryUI

struct ShortcutsDialog: View {
    @Bindable var shortcuts: ShortcutsModel
    let prefs: SettingsPrefStore
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.keyboard, title: L.s("keys.title"), dismiss: dismiss, id: "shortcuts-dialog") {
            KitText(L.s("keys.subtitle"), .small, tone: .secondary)
            SettingsRow(L.s("keys.hints"), detail: L.s("keys.hintsHint")) {
                KitToggle(L.s("keys.hints"), id: "shortcuts-key-hints", isOn: Binding(get: { prefs.flag("keyHints") }, set: { prefs.setFlag("keyHints", $0) }))
            }
            ScrollView {
                VStack(alignment: .leading, spacing: Space.xxl) {
                    ForEach(shortcuts.groups, id: \.id) { g in
                        VStack(alignment: .leading, spacing: Space.xs) {
                            SectionLabel(L.s("keys.group.\(g.id)"))
                            if g.id == "workspace" { KitText(L.s("keys.workspaceNote"), .caption, tone: .tertiary).padding(.horizontal, Space.md) }
                            ForEach(Array(g.rows.enumerated()), id: \.offset) { _, r in
                                HStack(spacing: Space.md) {
                                    KitText(ShortcutsModel.name(r.id), .body).frame(maxWidth: .infinity, alignment: .leading)
                                    HStack(spacing: Space.xs) { ForEach(Array(r.display.enumerated()), id: \.offset) { _, k in KeyHint(k) } }
                                }
                                .padding(.horizontal, Space.md)
                                .frame(minHeight: Size.row)
                                .accessibilityElement(children: .combine)
                                .kitID("row", "shortcut-\(g.id)-\(r.id)")
                            }
                        }
                    }
                }
            }
            .frame(maxHeight: Size.dialogList)
        } footer: {
            Spacer()
            KitButton(L.s("whatsNew.close"), id: "shortcuts-close", action: dismiss)
        }
    }
}
