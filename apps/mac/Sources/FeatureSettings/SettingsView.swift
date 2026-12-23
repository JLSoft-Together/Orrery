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
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: Space.md) {
                    ForEach(SettingsNavGroup.all) { group in
                        VStack(alignment: .leading, spacing: Space.xxs) {
                            KitText(L.s(group.titleKey), .caption, tone: .tertiary)
                                .accessibilityAddTraits(.isHeader)
                                .padding(.horizontal, Space.md)
                                .kitID("text", "settings-group-\(group.titleKey)")
                            ForEach(group.pages) { row($0, searching: searching, n: counts[$0] ?? 0) }
                        }
                    }
                }
            }
            .scrollIndicators(.never)
        }
        .padding(.horizontal, Space.md)
        .padding(.vertical, back == nil ? Space.md : 0)
        .frame(width: D.navWidth)
        .frame(maxHeight: .infinity, alignment: .top)
    }

    private func row(_ p: SettingsPage, searching: Bool, n: Int) -> some View {
        let on = model.page == p && !searching
        return ListRow(L.s(p.titleKey), selected: on, onTap: { model.select(p) }) {
            KitIcon(p.icon, size: .md, tone: on ? .primary : .tertiary)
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
}

public struct SettingsContent: View {
    @Bindable var model: SettingsModel

    public init(model: SettingsModel) {
        self.model = model
    }

    public var body: some View {
        VStack(spacing: 0) {
            if model.trimmedQuery.isEmpty { head }
            ScrollViewReader { proxy in
                ScrollView(.vertical) {
                    VStack(alignment: .leading, spacing: D.sectionGap) {
                        if model.trimmedQuery.isEmpty {
                            pageBody
                        } else {
                            SettingsSearchResults(model: model)
                        }
                    }
                    .frame(maxWidth: D.column, alignment: .leading)
                    .padding(.horizontal, D.columnMargin)
                    .padding(.top, bodyTop)
                    .padding(.bottom, Space.x3)
                    .frame(maxWidth: .infinity)
                    .id(Self.top)
                }
                .onChange(of: [model.page.id, model.tab]) { proxy.scrollTo(Self.top, anchor: .top) }
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .overlay { if model.dialog != .pairPhone { RemoteAskCard(remote: model.remote) } }
        .overlay { RecoveryOverlays(model: model) }
        .onDisappear { model.leaveSetup(model.page) }
        .onAppear { model.reload() }
        .task(id: model.page) { await model.refreshPage() }
    }

    private static let top = "settings-top"

    private var showsTabs: Bool { !model.page.tabs.isEmpty && model.pageLock == nil }

    private var bodyTop: CGFloat {
        if !model.trimmedQuery.isEmpty { return D.pagePadTop }
        return showsTabs ? Space.xl : D.sectionGap
    }

    private var head: some View {
        VStack(alignment: .leading, spacing: Space.lg) {
            SetPageHeader(page: model.page)
            if showsTabs {
                SettingsTabBar(model: model)
            }
        }
        .frame(maxWidth: D.column, alignment: .leading)
        .padding(.horizontal, D.columnMargin)
        .padding(.top, D.pagePadTop)
        .frame(maxWidth: .infinity)
    }

    @ViewBuilder private var pageBody: some View {
        switch model.page {
        case .general: GeneralPage(model: model)
        case .appearance: AppearancePage(model: model)
        case .terminal: TerminalPage(model: model)
        case .agents: AgentsPage(model: model)
        case .notify: NotifyPage(model: model)
        case .remote: RemotePage(model: model)
        case .telegram: TelegramPage(model: model)
        case .devices: AndroidPage(model: model)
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
