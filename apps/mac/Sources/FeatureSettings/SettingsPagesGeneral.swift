import SwiftUI
import OrreryBridge
import OrreryUI

struct GeneralPage: View {
    @Bindable var model: SettingsModel

    private let awakeModes = ["off", "running", "plugged"]

    var body: some View {
        SectionLabel(L.s("set.general.app"))
        SettingsRow(L.s("settings.language"), detail: L.s("settings.language.detail")) {
            Segmented(AppLanguage.allCases.map { ($0, L.s($0.labelKey)) }, selection: $model.language)
        }
        .settingsFlash(model.flash == "language")
        SectionLabel(L.s("set.general.system"))
        loginRow.settingsFlash(model.flash == "loginItem")
        awakeRow.settingsFlash(model.flash == "awake")
        StatusLine(store: model.channels)
    }

    @ViewBuilder private var loginRow: some View {
        let store = model.channels
        if model.loginItem != nil {
            loginControl(model.loginState)
        } else {
            switch store.load("ccm:login-item") {
            case .ready(let v): loginControl(v.bool)
            case .failed(let e):
                SettingsRow(L.s("set.general.login"), detail: L.s("set.general.loginHint")) { KitToggle(L.s("set.general.login"), isOn: .constant(false)).disabled(true) }
                ChannelErrorNote(error: e)
            case .idle, .loading:
                SettingsRow(L.s("set.general.login"), detail: L.s("set.general.loginHint")) { ShimmerRows(count: 1) }
            }
        }
    }

    @ViewBuilder private func loginControl(_ on: Bool?) -> some View {
        SettingsRow(L.s("set.general.login"), detail: L.s(on == nil ? "set.general.loginNa" : "set.general.loginHint")) {
            KitToggle(L.s("set.general.login"), isOn: Binding(get: { on ?? false }, set: { v in model.startLogin(v) }))
                .disabled(on == nil || model.channels.busy != nil)
        }
    }

    private var awakeRow: some View {
        let state = model.channels.value("ccm:awake-state")
        let cur = state?["mode"]?.string ?? ""
        let holding = state?["holding"]?.bool == true
        return VStack(alignment: .leading, spacing: 0) {
            SettingsRow(L.s("set.general.awake"), detail: L.s(holding ? "set.general.awakeHolding" : "set.general.awakeHint")) {
                Segmented(awakeModes.map { ($0, L.s("set.general.awake.\($0)")) }, selection: Binding(
                    get: { cur },
                    set: { m in model.channels.start("ccm:awake-mode", [.string(m)], then: .store("ccm:awake-state")) }
                ))
                .disabled(state == nil || model.channels.busy != nil)
            }
            if let e = model.channels.load("ccm:awake-state").error { ChannelErrorNote(error: e) }
        }
    }
}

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
        SectionLabel(L.s("settings.terminal"))
        SettingsRow(L.s("settings.fontSize"), detail: L.s("settings.fontSize.detail")) {
            KitStepper(L.s("settings.fontSize"), value: model.terminalFontSize, range: SettingsModel.fontRange, format: { L.f("settings.fontSize.value", $0) }) {
                model.terminalFontSize = $0
            }
        }
        .settingsFlash(model.flash == "termFont")
    }
}

struct WorkspacePage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SectionLabel(L.s("settings.agents"))
        SettingsRow(L.s("settings.agent"), detail: L.s("settings.agent.detail")) {
            Segmented(LaunchAgent.allCases.map { ($0, L.s("launch.agent.\($0.rawValue)")) }, selection: $model.defaultAgent)
        }
        .settingsFlash(model.flash == "defaultAgent")
        InlineNote(L.s("set.workspace.note"), tone: .tertiary)
            .padding(.vertical, Space.sm)
    }
}

struct NotifyPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
        SectionLabel(L.s("set.notify.app"))
        SettingsRow(L.s("settings.notify"), detail: model.notificationsBlocked ? L.s("set.notify.blocked") : L.s("settings.notify.detail")) {
            KitToggle(L.s("settings.notify"), isOn: $model.notifications)
        }
        .settingsFlash(model.flash == "notifications")
        SettingsRow(L.s("set.notify.clash"), detail: L.s("set.notify.clashHint")) {
            KitToggle(L.s("set.notify.clash"), isOn: $model.clashToast)
        }
        .settingsFlash(model.flash == "clashToast")
        SettingsRow(L.s("set.workspace.queueAuto"), detail: L.s("set.workspace.queueAutoHint")) {
            KitToggle(L.s("set.workspace.queueAuto"), isOn: $model.queueAutoFill)
        }
        .settingsFlash(model.flash == "queueAutoFill")
        KitText(L.s("set.notify.osHint"), .small, tone: .tertiary, lines: 2).padding(.vertical, Space.md)
        SectionLabel(L.s("set.tele.title"))
        ChannelGate(load: model.channels.load("ccm:telegram-state")) { v in telegram(TeleSteps(v)) }
            .settingsFlash(model.flash == "telegram")
        SectionLabel(L.s("set.notify.phone"))
        ChannelGate(load: model.channels.load("ccm:phone-state")) { v in phone(v) }
            .settingsFlash(model.flash == "phone")
        StatusLine(store: model.channels)
    }

    private func step(_ done: Bool, _ key: String) -> some View {
        Chip(L.s(key), icon: done ? .done : .idle, tone: done ? .status(.done) : .tertiary)
    }

    @ViewBuilder private func telegram(_ st: TeleSteps) -> some View {
        let busy = model.channels.busy != nil
        FlowRow {
            step(st.bot, "set.tele.step.bot")
            step(st.paired, "set.tele.step.paired")
            step(st.enabled, "set.tele.step.enabled")
            step(st.receiving, "set.tele.step.receiving")
        }
        .padding(.vertical, Space.md)
        SettingsRow(L.s("set.tele.enabled"), detail: st.bot ? nil : L.s("set.tele.enabledHint")) {
            KitToggle(L.s("set.tele.enabled"), isOn: Binding(
                get: { st.enabled },
                set: { v in model.channels.start("ccm:telegram-set", [.object(["enabled": .bool(v)])], then: .refetch("ccm:telegram-state")) }
            ))
            .disabled(!st.bot || busy)
        }
        ValueRow(title: L.s("set.tele.owner"), value: st.owner ?? L.s("set.tele.noOwner"))
        SettingsRow(L.s("set.tele.receiving"), detail: L.s("set.tele.receivingHint")) { YesNo(on: st.receiving) }
        if let e = st.lastError { InlineNote(e, tone: .status(.error), icon: .toolFailed).padding(.vertical, Space.sm) }
        SettingsRow(L.s("set.tele.test")) {
            KitButton(L.s("set.tele.test"), icon: .send, disabled: !st.bot || busy) {
                model.channels.start("ccm:telegram-test", [], then: .note)
            }
        }
    }

    @ViewBuilder private func phone(_ v: JSONValue?) -> some View {
        SettingsRow(L.s("set.phone.enabled")) { YesNo(on: v?["enabled"]?.bool ?? false) }
        SettingsRow(L.s("set.phone.configured")) { YesNo(on: v?["configured"]?.bool ?? false) }
        ValueRow(title: L.s("set.phone.channel"), value: v?["channel"]?.string ?? "ntfy")
        ValueRow(title: L.s("set.phone.idle"), value: L.f("set.minutes", v?["idleMinutes"]?.int ?? 0))
    }
}
