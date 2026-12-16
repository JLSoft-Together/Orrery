import SwiftUI
import OrreryBridge
import OrreryUI

struct AppearancePage: View {
    @Bindable var model: SettingsModel

    private var starsAvailable: Bool { ThemePicker.cards.filter { $0.keys.contains(model.theme.id.rawValue) }.contains(where: \.stars) }

    var body: some View {
        SectionLabel(L.s("mist.settings.palette"))
        PaletteGrid(theme: model.theme, prefs: model.appearance)
            .settingsFlash(model.flash == "theme")
        SettingsRow(L.s("mist.settings.mode"), detail: L.s("mist.settings.modeHint")) {
            Segmented(
                ThemeMode.allCases.map { ($0, L.s($0 == .system ? "themeV96.system" : $0 == .light ? "settings.themeLight" : "settings.themeDark")) },
                selection: Binding(get: { model.theme.mode }, set: { model.theme.setMode($0) }),
                disabled: Set(ThemeMode.allCases.filter { !ThemePicker.modeAvailable($0, current: model.theme.id) }),
                id: "settings-mode"
            )
        }
        .settingsFlash(model.flash == "mode")
        SectionLabel(L.s("mist.settings.surface"))
        SettingsRow(L.s("mist.settings.clearTerm"), detail: L.s("mist.settings.clearTermHint")) {
            KitToggle(L.s("mist.settings.clearTerm"), id: "settings-clear-term", isOn: Bindable(model.appearance).clearTerm)
        }
        .settingsFlash(model.flash == "clearTerm")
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
        SettingsRow(L.s("themeV96.density.label"), detail: L.s("themeV96.density.hint")) {
            Segmented(AppearancePrefs.densities.map { ($0, L.s("themeV96.density.\($0)")) }, selection: Bindable(model.appearance).density, id: "settings-density")
        }
        .settingsFlash(model.flash == "density")
        SettingsRow(L.s("mist.settings.stars"), detail: L.s(starsAvailable ? "themeV95.starsHint" : "mist.settings.starsOnly")) {
            KitToggle(L.s("mist.settings.stars"), id: "settings-stars", isOn: Bindable(model.theme).starsPref)
                .disabled(!starsAvailable)
        }
        .settingsFlash(model.flash == "stars")
        SettingsRow(L.s("themeV95.starsPanels"), detail: L.s("themeV95.starsPanelsHint")) {
            KitToggle(L.s("themeV95.starsPanels"), id: "settings-stars-panels", isOn: Bindable(model.appearance).starsPanels)
                .disabled(!starsAvailable)
        }
        .settingsFlash(model.flash == "starsPanels")
        SettingsRow(L.s("set.footerSys"), detail: L.s("set.footerSysHint")) {
            KitToggle(L.s("set.footerSys"), id: "settings-footer-sys", isOn: Bindable(model.appearance).footerSys)
        }
        .settingsFlash(model.flash == "footerSys")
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
