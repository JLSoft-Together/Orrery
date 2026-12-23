import SwiftUI
import OrreryBridge
import OrreryUI

private typealias D = Dim.SettingsPage

public struct SettingsNav: View {
    @Bindable var model: SettingsModel
    let back: (() -> Void)?

    public init(model: SettingsModel, back: (() -> Void)? = nil) {
        self.model = model
        self.back = back
    }

    public var body: some View {
        let searching = !model.trimmedQuery.isEmpty
        let counts = searching ? model.hitCounts : [:]
        VStack(alignment: .leading, spacing: Space.xxs) {
            if let back {
                ListRow(L.s("settings.back"), onTap: back) {
                    KitIcon(.chevronLeft, size: .md, tone: .secondary)
                } trailing: {
                    EmptyView()
                }
                .frame(height: D.navHead)
                .kitID("row", "settings-back")
            }
            SettingsSearchField(L.s("set.search"), query: $model.query, id: KeyFocus.settingsSearchID, onSubmit: { model.jumpFirst() })
                .padding(.bottom, Space.sm)
            ForEach(SettingsPage.allCases) { p in
                let n = counts[p] ?? 0
                ListRow(L.s(p.titleKey), selected: model.page == p && !searching, onTap: { model.select(p) }) {
                    KitIcon(p.icon, size: .md, tone: model.page == p && !searching ? .primary : .tertiary)
                } trailing: {
                    if searching {
                        KitText("\(n)", .small, tone: n > 0 ? .secondary : .tertiary)
                            .monospacedDigit()
                            .frame(minWidth: D.countMin, alignment: .trailing)
                    }
                }
                .opacity(searching && n == 0 ? Dim.Button.disabled : 1)
                .kitID("row", "settings-page-\(p.id)")
            }
            Spacer(minLength: 0)
        }
        .padding(.horizontal, Space.md)
        .padding(.vertical, back == nil ? Space.md : 0)
        .frame(width: D.navWidth)
        .frame(maxHeight: .infinity, alignment: .top)
    }
}

public struct SettingsContent: View {
    @Bindable var model: SettingsModel

    public init(model: SettingsModel) {
        self.model = model
    }

    public var body: some View {
        ScrollView(.vertical) {
            VStack(alignment: .leading, spacing: D.sectionGap) {
                if model.trimmedQuery.isEmpty {
                    SetPageHeader(page: model.page)
                    pageBody
                } else {
                    SettingsSearchResults(model: model)
                }
            }
            .frame(maxWidth: D.column, alignment: .leading)
            .padding(.horizontal, D.columnMargin)
            .padding(.top, D.pagePadTop)
            .padding(.bottom, Space.x3)
            .frame(maxWidth: .infinity)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .overlay { if model.dialog != .pairPhone { RemoteAskCard(remote: model.remote) } }
        .overlay { RecoveryOverlays(model: model) }
        .onDisappear { model.leaveSetup(model.page) }
        .onAppear { model.reload() }
        .task(id: model.page) { await model.refreshPage() }
    }

    @ViewBuilder private var pageBody: some View {
        switch model.page {
        case .general: GeneralPage(model: model)
        case .appearance: AppearancePage(model: model)
        case .terminal: TerminalPage(model: model)
        case .agents: AgentsPage(model: model)
        case .notify: NotifyPage(model: model)
        case .connect: ConnectPage(model: model)
        case .shortcuts: ShortcutsPage(model: model)
        case .about: AboutPage(model: model)
        }
    }
}

public struct SettingsView: View {
    @Bindable var model: SettingsModel

    public init(model: SettingsModel) {
        self.model = model
    }

    public var body: some View {
        HStack(spacing: 0) {
            SettingsNav(model: model)
                .kitSurface(.chrome)
                .hairline(.trailing)
            SettingsContent(model: model)
                .kitSurface(.surface)
        }
        .themed(model.theme)
        .preferredColorScheme(model.theme.palette.isDark ? .dark : .light)
    }
}

struct SettingsSearchResults: View {
    @Bindable var model: SettingsModel

    var body: some View {
        let hits = model.hits
        if hits.isEmpty {
            EmptyState(.search, title: L.s("set2.search.emptyTitle"), message: L.s("set2.search.emptyBody")) {
                KitButton(L.s("set2.search.clear"), id: "settings-search-clear") { model.query = "" }
            }
            .kitID("empty", "settings-search-empty")
            .frame(maxWidth: .infinity)
            .padding(.top, Space.x3)
        } else {
            VStack(alignment: .leading, spacing: D.titleGap) {
                KitText(L.f("set.searchCount", hits.count), .small, tone: .tertiary)
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(Array(hits.enumerated()), id: \.element.id) { i, e in
                        ListRow(L.s(e.labelKey), onTap: { model.jump(e) }) {
                            KitIcon(e.page.icon, size: .md, tone: .tertiary)
                        } extra: {
                            if let d = e.detailKey { KitText(L.s(d), .small, tone: .tertiary).frame(maxWidth: D.hitDetailMax, alignment: .trailing) }
                        } trailing: {
                            Tag(L.s(e.page.titleKey))
                        }
                        .kitID("row", "set-hit-\(i)")
                    }
                }
                .padding(.vertical, Space.sm)
                .modifier(SetCard())
            }
        }
    }
}
