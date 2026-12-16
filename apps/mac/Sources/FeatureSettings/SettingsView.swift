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
                .frame(width: Size.settingsNavWide)
                .frame(maxHeight: .infinity, alignment: .top)
                .kitSurface(.chrome)
                .hairline(.trailing)
            VStack(spacing: 0) {
                PageHeader(model.page.icon, title: L.s(model.page.titleKey)) {
                    Spacer(minLength: 0)
                    KitText(L.s("settings.notifications"), .small, tone: .secondary)
                    KitToggle(L.s("settings.notifications"), id: "settings-notifications", isOn: $model.notifications)
                }
                ScrollView(.vertical) {
                    VStack(alignment: .leading, spacing: 0) { content }
                        .frame(maxWidth: Size.settingsContentMax, alignment: .leading)
                        .padding(.horizontal, Space.x3)
                        .padding(.bottom, Space.x3)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .kitSurface(.surface)
        .overlay { SettingsDialogLayer(model: model) }
        .themed(model.theme)
        .preferredColorScheme(model.theme.palette.isDark ? .dark : .light)
        .onAppear { model.reload() }
        .task(id: model.page) { await model.refreshPage() }
    }

    private var nav: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            SettingsSearchField(L.s("set.search"), query: $model.query, id: "settings-search", onSubmit: { model.jumpFirst() })
                .padding(.bottom, Space.sm)
            ForEach(SettingsPage.allCases) { p in
                ListRow(L.s(p.titleKey), selected: model.page == p && model.query.isEmpty, onTap: { model.select(p) }) {
                    KitIcon(p.icon, size: .md, tone: model.page == p ? .primary : .tertiary)
                } trailing: {
                    if model.isLocked(p) { KitIcon(.info, size: .sm, tone: .tertiary) }
                }
                .kitID("row", "settings-page-\(p.id)")
            }
        }
        .padding(Space.md)
    }

    @ViewBuilder private var content: some View {
        if model.query.trimmingCharacters(in: .whitespaces).isEmpty {
            page
        } else {
            results
        }
    }

    @ViewBuilder private var results: some View {
        let hits = model.hits
        KitText(L.f("set.searchCount", hits.count), .small, tone: .tertiary).padding(.vertical, Space.md)
        ForEach(Array(hits.enumerated()), id: \.element.id) { i, e in
            ListRow(L.s(e.labelKey), onTap: { model.jump(e) }) {
                KitIcon(e.page.icon, size: .md, tone: .tertiary)
            } trailing: {
                KitText(L.s(e.page.titleKey), .small, tone: .tertiary)
            }
            .kitID("row", "set-hit-\(i)")
        }
    }

    @ViewBuilder private var page: some View {
        if let lock = model.lock {
            lockedView(lock)
        } else {
            pageBody
        }
    }

    private func lockedView(_ lock: SettingsPageLock) -> some View {
        EmptyState(.info, title: L.s("v117set.lock.title"), message: L.s(lock.reasonKey)) {
            KitButton(L.s(lock.actionKey), id: "settings-locked-open") { model.select(lock.target) }
        }
        .kitID("empty", "settings-locked")
        .frame(maxWidth: .infinity)
    }

    @ViewBuilder private var pageBody: some View {
        switch model.page {
        case .general: GeneralPage(model: model)
        case .appearance: AppearancePage(model: model)
        case .workspace: WorkspacePage(model: model)
        case .notify: NotifyPage(model: model)
        case .remote: RemotePage(model: model)
        case .devices: DevicesPage(model: model)
        case .accounts: AccountsPage(model: model)
        case .integrations: IntegrationsPage(model: model)
        case .data: DataPage(model: model)
        case .about:
            AboutPage(about: model.about, flash: model.flash) { model.open($0) }
            PrefFlagRow(model: model, id: "bugReportNudge")
            if NativeRoutes.gateOpen { ForceWebCard(model: model) }
        case .shortcuts: ShortcutsPage(shortcuts: model.shortcuts, flash: model.flash == "shortcuts")
        }
    }
}
