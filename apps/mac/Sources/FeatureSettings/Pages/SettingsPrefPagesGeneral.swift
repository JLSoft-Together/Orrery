import SwiftUI
import OrreryBridge
import OrreryUI

struct GeneralPrefRows: View {
    let model: SettingsModel
    let part: Part

    enum Part { case app, system }

    var body: some View {
        switch part {
        case .app:
            PrefFlagRow(model: model, id: "keyHints")
            PrefFlagRow(model: model, id: "tips")
        case .system:
            PrefChoiceRow(model: model, id: "restore") { L.s("wsRestore.modes.\($0)") }
        }
    }
}

struct WorkspacePrefGroups: View {
    let model: SettingsModel

    var body: some View {
        menuRows
        paneRows
        editorRows
    }

    @ViewBuilder private var menuRows: some View {
        SectionLabel(L.s("mist.settings.clickMenuGroup"))
        PrefFlagRow(model: model, id: "clickMenu")
        PrefFlagRow(model: model, id: "menuToast")
    }

    @ViewBuilder private var paneRows: some View {
        SectionLabel(L.s("mist.settings.panesGroup"))
        ForEach(["dim", "compactAuto", "agentShim", "foldMerged", "devPreviewAutoOpen", "freqCommands", "dust", "secretGuard"], id: \.self) { id in
            PrefFlagRow(model: model, id: id)
        }
        PrefChoiceRow(model: model, id: "fileIcons") { L.s($0 == "atom" ? "settings.fileIconsAtom" : "settings.fileIconsSimple") }
    }

    @ViewBuilder private var editorRows: some View {
        let prefs = model.prefs
        SectionLabel(L.s("set.workspace.editor"))
        PrefChoiceRow(model: model, id: "autoSave") { L.s("settings.autoSaveMode.\($0)") }
        if prefs.choice("autoSave") == "afterDelay" {
            PrefCountRow(model: model, id: "autoSaveDelay", label: PrefLabels.millis)
        }
        PrefFlagRow(model: model, id: "minimap")
        PrefFlagRow(model: model, id: "shell")
        PrefFlagRow(model: model, id: "shellDone", enabled: prefs.flag("shell"))
        if prefs.flag("shell") && prefs.flag("shellDone") {
            PrefCountRow(model: model, id: "shellDoneSeconds", label: PrefLabels.seconds)
        }
        SettingsRow(L.s("shortcutsV109.title"), detail: L.s("shortcutsV109.hint")) {
            KitButton(L.s("set.field.open"), icon: .keyboard, id: "settings.field.shortcuts") { model.select(.shortcuts) }
        }
        .settingsFlash(model.flash == "shortcuts")
    }
}
