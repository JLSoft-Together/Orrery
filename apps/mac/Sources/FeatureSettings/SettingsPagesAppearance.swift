import SwiftUI
import OrreryBridge
import OrreryUI

struct AppearancePage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SectionLabel(L.s("settings.appearance"))
        SettingsRow(L.s("settings.theme")) {
            Picker(L.s("settings.theme"), selection: Bindable(model.theme).id) {
                ForEach(ThemeId.allCases) { Text($0.label).tag($0) }
            }
            .labelsHidden()
            .fixedSize()
        }
        .settingsFlash(model.flash == "theme")
        SettingsRow(L.s("settings.motion"), detail: L.s("settings.motion.detail")) {
            Segmented(MotionMode.allCases.map { ($0, L.s("motion.\($0.rawValue)")) }, selection: Binding(
                get: { model.theme.motion },
                set: { model.theme.motionPref = $0 }
            ))
        }
        .settingsFlash(model.flash == "motion")
        SettingsRow(L.s("settings.zoom"), detail: L.s("settings.zoom.detail")) {
            HStack(spacing: Space.md) {
                IconButton(.minus, label: L.s("cmd.zoomOut")) { model.theme.applyZoom(.zoomOut) }
                KitText(L.f("settings.zoom.value", model.theme.zoomPercent), .small, tone: .secondary).monospacedDigit()
                IconButton(.plus, label: L.s("cmd.zoomIn")) { model.theme.applyZoom(.zoomIn) }
                KitButton(L.s("settings.zoom.reset")) { model.theme.applyZoom(.reset) }
            }
        }
        .settingsFlash(model.flash == "zoom")
        SectionLabel(L.s("settings.fonts"))
        SettingsRow(L.s("settings.uiFont"), detail: L.s("settings.uiFont.detail")) {
            fontField(.ui, selection: Bindable(model.theme).uiFontId)
        }
        .settingsFlash(model.flash == "uiFont")
        SettingsRow(L.s("settings.codeFont"), detail: L.s("settings.codeFont.detail")) {
            fontField(.code, selection: Bindable(model.theme).codeFontId)
        }
        .settingsFlash(model.flash == "codeFont")
        SectionLabel(L.s("settings.terminal"))
        SettingsRow(L.s("settings.fontSize"), detail: L.s("settings.fontSize.detail")) {
            KitStepper(L.s("settings.fontSize"), value: model.terminalFontSize, range: SettingsModel.fontRange, format: { L.f("settings.fontSize.value", $0) }) {
                model.terminalFontSize = $0
            }
        }
        .settingsFlash(model.flash == "termFont")
    }

    private func fontField(_ kind: FontKind, selection: Binding<String>) -> some View {
        let choices = Fonts.choices(kind)
        let current = choices.first { $0.id == selection.wrappedValue }
        let entries = choices.map { c in
            MenuEntry(id: c.id, title: FontLabel.title(c), icon: c.id == selection.wrappedValue ? .done : .idle) { selection.wrappedValue = c.id }
        }
        return MenuField(.textSize, value: current.map(FontLabel.title) ?? L.s("font.system"), entries: entries)
            .frame(width: Size.fontField)
    }
}

enum FontLabel {
    static func title(_ c: FontChoice) -> String {
        c.id == FontSelection.systemId ? L.s("font.system") : c.name
    }
}
