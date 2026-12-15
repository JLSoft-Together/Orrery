import SwiftUI
import OrreryBridge
import OrreryUI

public struct SettingsView: View {
    @Bindable var model: SettingsModel

    public init(model: SettingsModel) {
        self.model = model
    }

    public var body: some View {
        VStack(spacing: 0) {
            PageHeader(.settings, title: L.s("settings.title")) { Spacer(minLength: 0) }
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: 0) {
                    SectionLabel(L.s("settings.appearance"))
                    SettingsRow(L.s("settings.theme")) {
                        Segmented(ThemeId.allCases.map { ($0, L.s($0.labelKey)) }, selection: Bindable(model.theme).id)
                    }
                    SettingsRow(L.s("settings.language"), detail: L.s("settings.language.detail")) {
                        Segmented(AppLanguage.allCases.map { ($0, L.s($0.labelKey)) }, selection: $model.language)
                    }
                    SectionLabel(L.s("settings.terminal"))
                    SettingsRow(L.s("settings.fontSize"), detail: L.s("settings.fontSize.detail")) {
                        KitStepper(L.s("settings.fontSize"), value: model.terminalFontSize, range: SettingsModel.fontRange, format: { L.f("settings.fontSize.value", $0) }) {
                            model.terminalFontSize = $0
                        }
                    }
                    SectionLabel(L.s("settings.agents"))
                    SettingsRow(L.s("settings.agent"), detail: L.s("settings.agent.detail")) {
                        Segmented(LaunchAgent.allCases.map { ($0, L.s("launch.agent.\($0.rawValue)")) }, selection: $model.defaultAgent)
                    }
                    SectionLabel(L.s("settings.notifications"))
                    SettingsRow(L.s("settings.notify"), detail: L.s("settings.notify.detail")) {
                        KitToggle(L.s("settings.notify"), isOn: $model.notifications)
                    }
                }
                .padding(.horizontal, Space.x3)
                .padding(.bottom, Space.x3)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .kitSurface(.surface)
        .environment(model.theme)
        .preferredColorScheme(model.theme.palette.isDark ? .dark : .light)
        .onAppear { model.reload() }
    }
}
