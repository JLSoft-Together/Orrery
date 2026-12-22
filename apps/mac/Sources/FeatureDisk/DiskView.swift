import SwiftUI
import OrreryBridge
import OrreryUI

public struct DiskView: View {
    @Bindable var model: DiskModel

    @ViewBuilder private var content: some View {
        switch model.tools.tab {
        case .files:
            DiskVolumes(model: model)
            if let s = model.status.value, !s.indexed { InlineNote(L.s("disk.notIndexed")) }
            DiskToolbar(model: model)
            DiskBanners(model: model)
            DiskBody(model: model)
            KitText(L.s("disk.safety"), .caption, tone: .tertiary, lines: 2)
        case .clean: CleanView(model: model.tools.clean, root: model.path)
        case .dupes: DupesView(model: model.tools.dupes)
        case .apps: AppsView(model: model.tools.apps)
        case .snapshots: SnapView(model: model.tools.snap)
        case .move: MoveView(model: model.tools.move)
        case .memory: MemoryView(model: model.tools.memory)
        case .organize: OrganizeView(model: model.tools.organize)
        case .agent: AgentDataView(model: model.tools.agent)
        }
    }

    private var tabs: some View {
        ViewThatFits(in: .horizontal) {
            tabRow(DiskTab.allCases)
            VStack(alignment: .leading, spacing: Space.xs) {
                tabRow(Array(DiskTab.allCases.prefix(5)))
                tabRow(Array(DiskTab.allCases.dropFirst(5)))
            }
        }
    }

    private func tabRow(_ list: [DiskTab]) -> some View {
        Segmented(list.map { ($0, L.s("m6.tab.\($0.rawValue)")) }, selection: Binding(get: { model.tools.tab }, set: { model.tools.tab = $0 }), label: L.s("m6.tab.label"))
    }

    public init(model: DiskModel) {
        self.model = model
    }

    public var body: some View {
        VStack(spacing: 0) {
            PageHeader(.disk, title: L.s("disk.title")) {
                Spacer(minLength: Space.md)
                KitButton(L.s("disk.reload"), icon: .refresh, variant: .ghost, disabled: model.volumes.isLoading) { Task { await model.reload() } }
            }
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: Space.xl) {
                    if let e = model.unavailable {
                        EmptyState(.disk, title: L.s("disk.unavailable.title"), message: L.s(e.key) + (e.detail.isEmpty ? "" : " " + e.detail))
                    } else {
                        tabs
                        content
                    }
                }
                .padding(Space.xxl)
            }
        }
        .elevation(.raised, surface: .surface)
        .overlay {
            if model.tools.tab == .organize { OrganizeConfirm(model: model.tools.organize) }
        }
        .task {
            model.tools.start()
            await model.reload()
        }
        .onDisappear { model.stop() }
    }
}

struct DiskVolumes: View {
    let model: DiskModel

    var body: some View {
        switch model.volumes {
        case .ready(let vs):
            KitGrid(vs, minWidth: Size.orbitCard) { v in
                Button { Task { await model.open(v.mount) } } label: {
                    Card(spacing: Space.sm, content: {
                        HStack(spacing: Space.sm) {
                            KitIcon(.disk, tone: .secondary)
                            KitText(v.title, .bodyStrong)
                        }
                        Meter(fraction: v.usedPct / 100, tone: DiskPresentation.usedTone(v), width: Size.orbitCard - Space.x4 * 2)
                        KitText(L.f("disk.free", DiskFormat.size(v.free), DiskFormat.size(v.total)), .caption, tone: .tertiary)
                    })
                }
                .buttonStyle(.plain)
                .accessibilityLabel(v.title)
            }
        case .failed:
            EmptyView()
        default:
            ShimmerRows(count: 1)
        }
    }
}

struct DiskToolbar: View {
    @Bindable var model: DiskModel

    var body: some View {
        HStack(spacing: Space.md) {
            IconButton(.up, label: L.s("disk.up")) { Task { await model.up() } }
            ScrollView(.horizontal) {
                HStack(spacing: Space.xs) {
                    ForEach(Array(model.crumbs.enumerated()), id: \.element.id) { i, c in
                        if i > 0 { KitText("/", .caption, tone: .tertiary) }
                        KitButton(c.label, variant: .ghost) { Task { await model.open(c.path) } }
                    }
                }
            }
            .scrollIndicators(.hidden)
            .frame(maxWidth: .infinity, alignment: .leading)
            KitTextField(L.s("disk.search"), text: $model.query, icon: .search)
                .frame(width: Size.findField)
                .onChange(of: model.query) { Task { await model.search() } }
            Segmented(DiskMode.allCases.map { ($0, L.s("disk.mode.\($0.rawValue)")) }, selection: $model.mode)
            if model.scanning {
                KitButton(L.s("disk.scanCancel"), icon: .stop) { Task { await model.cancelScan() } }
            } else {
                KitButton(L.s("disk.scan"), icon: .refresh, disabled: !model.canScan) { Task { await model.scan() } }
            }
        }
    }
}
