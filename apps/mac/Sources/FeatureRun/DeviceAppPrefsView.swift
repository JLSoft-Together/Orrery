import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceAppPrefsView: View {
    @Bindable var model: DeviceAppDataModel
    let entries: [PrefEntry]
    let hasOriginal: Bool
    @State private var revealed: Set<String> = []
    @FocusState private var setFocused: Bool

    var body: some View {
        if entries.isEmpty {
            EmptyState(.file, title: L.s("devtools.data.prefsEmpty.title"), message: L.s("devtools.data.prefsEmpty.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 2)
        } else {
            VStack(alignment: .leading, spacing: Space.sm) {
                HStack(spacing: Space.md) {
                    KitText(L.s("devtools.data.prefs.sensitiveHint"), .caption, tone: .tertiary, lines: 2).frame(maxWidth: .infinity, alignment: .leading)
                    KitButton(L.s("devtools.data.prefs.restore"), icon: .undo, disabled: !hasOriginal || model.working, id: "device-app-data-restore") { Task { await model.restorePrefs() } }
                }
                ScrollView(.vertical) {
                    Card(spacing: 0) {
                        ForEach(entries) { e in
                            row(e)
                            if model.editing == e.key { editor(e) }
                        }
                    }
                }
                .frame(maxHeight: DeviceToolLayout.bodyHeight)
            }
            .kitID("list", "device-app-data-prefs")
        }
    }

    private func row(_ e: PrefEntry) -> some View {
        HStack(alignment: .top, spacing: Space.md) {
            KitText(e.key, .small).frame(width: DeviceToolLayout.keyColumn, alignment: .leading)
            Chip(e.type, tone: .secondary)
            KitText(e.sensitive && !revealed.contains(e.key) ? String(repeating: "\u{2022}", count: 8) : e.value, .small, tone: .secondary, lines: 3).frame(maxWidth: .infinity, alignment: .leading)
            if e.sensitive { revealButton(e.key) } else if PrefRule.types.contains(e.type) {
                IconButton(.edit, label: L.f("devtools.data.prefs.editLabel", e.key), size: .xs, id: "device-app-data-edit-\(e.key)") { model.beginEdit(e) }
                    .disabled(model.working)
            }
        }
        .padding(.horizontal, Space.md)
        .padding(.vertical, Space.xs)
        .accessibilityElement(children: .combine)
    }

    private func revealButton(_ key: String) -> some View {
        let shown = revealed.contains(key)
        return IconButton(shown ? .shareOn : .read, label: L.f(shown ? "devtools.data.hideValue" : "devtools.data.showValue", key), size: .xs, id: "device-app-data-reveal-\(key)") {
            if shown { revealed.remove(key) } else { revealed.insert(key) }
        }
    }

    @ViewBuilder private func editor(_ e: PrefEntry) -> some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            if e.type == "set" {
                TextEditor(text: $model.edit.text)
                    .kitFont(.small)
                    .frame(height: DeviceToolLayout.setEditor)
                    .focused($setFocused)
                    .dialogRegister($setFocused)
                    .accessibilityLabel(L.f("devtools.data.prefs.editLabel", e.key))
                    .kitID("field", "device-app-data-edit-set")
                KitText(L.s("devtools.data.prefs.setHint"), .caption, tone: .tertiary)
            } else if e.type == "boolean" {
                Segmented([("true", "true"), ("false", "false")], selection: $model.edit.text, label: e.key, id: "device-app-data-edit-bool")
            } else {
                KitTextField(L.f("devtools.data.prefs.valuePlaceholder", e.type), text: $model.edit.text, id: "device-app-data-edit-field") { Task { await model.writePref() } }
            }
            if model.editAfter == nil { KitText(L.f("devtools.data.prefs.invalid", e.type), .caption, tone: .status(.error)) }
            HStack(spacing: Space.md) {
                Spacer(minLength: 0)
                KitButton(L.s("action.cancel"), id: "device-app-data-edit-cancel") { model.cancelEdit() }
                KitButton(L.s("devtools.data.prefs.save"), icon: .check, variant: .primary, disabled: !model.editChanged || model.working, id: "device-app-data-edit-save") { Task { await model.writePref() } }
            }
        }
        .padding(Space.md)
        .accessibilityElement(children: .contain)
    }
}
