import SwiftUI
import OrreryBridge
import OrreryUI

struct AppearancePage: View {
    @Bindable var model: SettingsModel

    private var starsAvailable: Bool { ThemePicker.cards.filter { $0.keys.contains(model.theme.id.rawValue) }.contains(where: \.stars) }

    var body: some View {
        if model.tab == "layout" { layout } else { themeTab }
    }

    @ViewBuilder private var themeTab: some View {
        SetGroup(L.s("mist.settings.palette")) {
            PaletteGrid(theme: model.theme, prefs: model.appearance)
                .padding(.vertical, Space.md)
                .settingsFlash(model.flash == "theme")
            SettingsRow(L.s("mist.settings.mode"), detail: L.s("set2.short.mode")) {
                Segmented(
                    ThemeMode.allCases.map { ($0, L.s($0 == .system ? "themeV96.system" : $0 == .light ? "settings.themeLight" : "settings.themeDark")) },
                    selection: Binding(get: { model.theme.mode }, set: { model.theme.setMode($0) }),
                    disabled: Set(ThemeMode.allCases.filter { !ThemePicker.modeAvailable($0, current: model.theme.id) }),
                    id: "settings-mode"
                )
            }
            .help(L.s("mist.settings.modeHint"))
            .settingsFlash(model.flash == "mode")
            background
        }
    }

    private var layout: some View {
        SetGroup(L.s("set2.group.size")) {
            SettingsRow(L.s("settings.zoom"), detail: L.s("settings.zoom.detail")) {
                HStack(spacing: Space.md) {
                    IconButton(.minus, label: L.s("cmd.zoomOut")) { model.theme.applyZoom(.zoomOut) }
                    KitText(L.f("settings.zoom.value", model.theme.zoomPercent), .small, tone: .secondary).monospacedDigit()
                    IconButton(.plus, label: L.s("cmd.zoomIn")) { model.theme.applyZoom(.zoomIn) }
                    KitButton(L.s("settings.zoom.reset")) { model.theme.applyZoom(.reset) }
                }
            }
            .settingsFlash(model.flash == "zoom")
            SettingsRow(L.s("themeV96.density.label"), detail: L.s("set2.short.density")) {
                Segmented(AppearancePrefs.densities.map { ($0, L.s("themeV96.density.\($0)")) }, selection: Bindable(model.appearance).density, id: "settings-density")
            }
            .help(L.s("themeV96.density.hint"))
            .settingsFlash(model.flash == "density")
            SettingsRow(L.s("settings.uiFont"), detail: L.s("set2.short.uiFont")) {
                fontField(.ui, selection: Bindable(model.theme).uiFontId)
            }
            .help(L.s("settings.uiFont.detail"))
            .settingsFlash(model.flash == "uiFont")
            SettingsRow(L.s("settings.codeFont"), detail: L.s("set2.short.codeFont")) {
                fontField(.code, selection: Bindable(model.theme).codeFontId)
            }
            .help(L.s("settings.codeFont.detail"))
            .settingsFlash(model.flash == "codeFont")
            motionAndFooter
        }
    }

    @ViewBuilder private var motionAndFooter: some View {
        SettingsRow(L.s("settings.motion"), detail: L.s("set2.short.motion")) {
            Segmented(MotionMode.allCases.map { ($0, L.s("motion.\($0.rawValue)")) }, selection: Binding(
                get: { model.theme.motion },
                set: { model.theme.motionPref = $0 }
            ), id: "settings-motion")
        }
        .help(L.s("settings.motion.detail"))
        .settingsFlash(model.flash == "motion")
        SettingsRow(L.s("set.footerSys"), detail: L.s("set.footerSysHint")) {
            KitSwitch(L.s("set.footerSys"), id: "settings-footer-sys", isOn: Bindable(model.appearance).footerSys)
        }
        .settingsFlash(model.flash == "footerSys")
    }

    @ViewBuilder private var background: some View {
        SettingsRow(L.s("mist.settings.clearTerm"), detail: L.s("mist.settings.clearTermHint")) {
            KitSwitch(L.s("mist.settings.clearTerm"), id: "settings-clear-term", isOn: Bindable(model.appearance).clearTerm)
        }
        .settingsFlash(model.flash == "clearTerm")
        SettingsRow(L.s("mist.settings.stars"), detail: L.s(starsAvailable ? "set2.short.stars" : "mist.settings.starsOnly")) {
            KitSwitch(L.s("mist.settings.stars"), id: "settings-stars", isOn: Bindable(model.theme).starsPref)
                .disabled(!starsAvailable)
        }
        .settingsFlash(model.flash == "stars")
        SettingsRow(L.s("themeV95.starsPanels"), detail: L.s("set2.short.starsPanels")) {
            KitSwitch(L.s("themeV95.starsPanels"), id: "settings-stars-panels", isOn: Bindable(model.appearance).starsPanels)
                .disabled(!starsAvailable)
        }
        .help(L.s("themeV95.starsPanelsHint"))
        .settingsFlash(model.flash == "starsPanels")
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
