import SwiftUI
import OrreryBridge
import OrreryUI

struct TerminalPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        let prefs = model.prefs
        SetGroup(L.s("settings.terminal")) {
            SettingsRow(L.s("settings.fontSize"), detail: L.s("settings.fontSize.detail")) {
                KitStepper(L.s("settings.fontSize"), value: model.terminalFontSize, range: SettingsModel.fontRange, format: { L.f("settings.fontSize.value", $0) }) {
                    model.terminalFontSize = $0
                }
            }
            .settingsFlash(model.flash == "termFont")
            PrefFlagRow(model: model, id: "shell")
            PrefFlagRow(model: model, id: "shellDone", enabled: prefs.flag("shell"))
            if prefs.flag("shell"), prefs.flag("shellDone") {
                PrefCountRow(model: model, id: "shellDoneSeconds", label: PrefLabels.seconds)
            }
        }
        SetGroup(L.s("set.workspace.editor")) {
            PrefChoiceRow(model: model, id: "autoSave") { L.s("settings.autoSaveMode.\($0)") }
            if prefs.choice("autoSave") == "afterDelay" {
                PrefCountRow(model: model, id: "autoSaveDelay", label: PrefLabels.millis)
            }
            PrefFlagRow(model: model, id: "minimap")
        }
        SetAdvanced(model: model, page: .terminal) {
            PrefFlagRow(model: model, id: "freqCommands")
        }
    }
}

struct AgentsPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        VStack(alignment: .leading, spacing: Dim.SettingsPage.sectionGap) {
            switch model.tab {
            case "accounts": accounts
            case "hooks": hooks
            default: session
            }
            StatusLine(store: model.channels)
        }
        .onDisappear { model.leaveSetup(.agents) }
    }

    @ViewBuilder private var session: some View {
        SetGroup(L.s("settings.agents")) {
            SettingsRow(L.s("settings.agent"), detail: L.s("settings.agent.detail")) {
                Segmented(LaunchAgent.allCases.map { ($0, L.s("launch.agent.\($0.rawValue)")) }, selection: $model.defaultAgent, id: "settings-default-agent")
            }
            .settingsFlash(model.flash == "defaultAgent")
        }
        SetGroup(L.s("set2.group.sessions")) {
            PrefCountRow(model: model, id: "maxPanes") { String($0) }
            PrefFlagRow(model: model, id: "dim")
            PrefFlagRow(model: model, id: "clickMenu")
            PrefFlagRow(model: model, id: "menuToast")
            SettingsRow(L.s("set.workspace.queueAuto"), detail: L.s("set.workspace.queueAutoHint")) {
                KitSwitch(L.s("set.workspace.queueAuto"), id: "settings.field.queueAutoFill", isOn: $model.queueAutoFill)
            }
            .settingsFlash(model.flash == "queueAutoFill")
            PrefFlagRow(model: model, id: "compactAuto")
            PrefFlagRow(model: model, id: "secretGuard")
            PrefFlagRow(model: model, id: "agentShim")
        }
    }

    @ViewBuilder private var accounts: some View {
        SetGroup(L.s("settings.page.accounts")) {
            AccountsSection(model: model)
        }
        SetGroup(L.s("set.int.github")) {
            IntegrationsSection(model: model)
        }
    }

    private var hooks: some View {
        SetGroup(L.s("m11.setup.group")) {
            BridgeSetupRows(model: model)
        }
    }
}
