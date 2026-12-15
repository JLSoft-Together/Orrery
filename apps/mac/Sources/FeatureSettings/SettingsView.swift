import SwiftUI
import OrreryBridge
import OrreryUI

public struct SettingsView: View {
    @Bindable var model: SettingsModel

    public init(model: SettingsModel) {
        self.model = model
    }

    public var body: some View {
        HStack(spacing: 0) {
            nav
                .frame(width: Size.settingsNav)
                .frame(maxHeight: .infinity, alignment: .top)
                .kitSurface(.chrome)
                .hairline(.trailing)
            VStack(spacing: 0) {
                PageHeader(model.page.icon, title: L.s("settings.page.\(model.page.rawValue)")) { Spacer(minLength: 0) }
                ScrollView(.vertical) {
                    VStack(alignment: .leading, spacing: 0) { page }
                        .padding(.horizontal, Space.x3)
                        .padding(.bottom, Space.x3)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .kitSurface(.surface)
        .environment(model.theme)
        .preferredColorScheme(model.theme.palette.isDark ? .dark : .light)
        .onAppear { model.reload() }
    }

    private var nav: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            ForEach(SettingsPage.allCases) { p in
                ListRow(L.s("settings.page.\(p.rawValue)"), selected: model.page == p, onTap: { model.page = p }) {
                    KitIcon(p.icon, size: .md, tone: model.page == p ? .primary : .tertiary)
                } trailing: {
                    EmptyView()
                }
            }
        }
        .padding(Space.md)
    }

    @ViewBuilder private var page: some View {
        switch model.page {
        case .general: GeneralPage(model: model)
        case .shortcuts: ShortcutsPage(entries: model.shortcuts)
        case .accounts: AccountsPage()
        case .help: HelpPage(about: model.about) { model.page = .shortcuts }
        }
    }
}

struct GeneralPage: View {
    @Bindable var model: SettingsModel

    var body: some View {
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
}
