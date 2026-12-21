import SwiftUI
import OrreryBridge
import OrreryUI

public struct UsageView: View {
    @Bindable var model: UsageModel
    @State private var picker = false
    @State private var timedOut = false
    @State private var attempt = 0
    let connection: ConnectionState
    let retry: (() -> Void)?

    public init(model: UsageModel, connection: ConnectionState = .live, retry: (() -> Void)? = nil) {
        self.model = model
        self.connection = connection
        self.retry = retry
    }

    public var body: some View {
        let r = model.report
        VStack(spacing: 0) {
            PageHeader(.usage, title: L.s("usage.title")) {
                Spacer(minLength: Space.md)
                UsageInfo()
                Segmented(UsageMetric.allCases.map { ($0, L.s("usage.metric.\($0.rawValue)")) }, selection: $model.metric, label: L.s("usage.metric"), id: "usage-metric")
                Segmented(UsagePeriod.allCases.map { ($0, L.s("usage.period.\($0.rawValue)")) }, selection: $model.period, label: L.s("usage.period"), id: "usage-period")
            }
            ScrollView(.vertical) {
                LazyVStack(alignment: .leading, spacing: Space.xl) {
                    HStack(alignment: .top, spacing: Space.lg) {
                        ForEach(r.quotas) { QuotaCard(data: $0) }
                    }
                    SectionLabel(L.s("usage.tokens"))
                    filters
                    tokens(r)
                }
                .padding(Space.xxl)
            }
        }
        .elevation(.raised, surface: .surface)
        .overlay {
            if picker {
                UsageProjectPicker(model: model, projects: r.detail?.projects ?? [], dismiss: { picker = false })
            }
        }
        .task(id: "\(r.hasUsage)-\(attempt)") {
            timedOut = false
            guard !r.hasUsage else { return }
            try? await Task.sleep(for: .seconds(UsageLoadState.timeoutSeconds))
            if !Task.isCancelled { timedOut = true }
        }
        .kitID("view", "usage")
    }

    @ViewBuilder private var filters: some View {
        if model.project != nil || model.model != nil {
            HStack(spacing: Space.md) {
                if let p = model.project { filterChip(UsageProjectSort.name(p), icon: .folder, id: "project") { model.project = nil } }
                if let m = model.model { filterChip(Format.shortModel(m) ?? m, icon: .model, id: "model") { model.model = nil } }
                KitButton(L.s("usage.clearFilters"), variant: .ghost, id: "usage-clear-filters") { model.clearFilters() }
            }
            .accessibilityElement(children: .contain)
        }
    }

    private func filterChip(_ text: String, icon: Icon, id: String, remove: @escaping () -> Void) -> some View {
        HStack(spacing: Space.xs) {
            Chip(text, icon: icon, id: "usage-filter-\(id)")
            IconButton(.close, label: L.s("usage.removeFilter"), size: .sm, id: "usage-filter-\(id)-remove", action: remove)
        }
    }

    private func totals(_ r: UsageReport) -> some View {
        HStack(spacing: Space.x4) {
            if let c = r.costs {
                StatBlock(UsageMoney.text(c.total), label: L.s("usage.col.cost"))
                StatBlock(UsageMoney.text(c.today), label: L.s("usage.col.todayCost"))
                if let avg = c.dailyAverage { StatBlock(UsageMoney.text(avg), label: L.s("usage.col.dailyAverage")) }
            }
            StatBlock(Format.tokens(r.total.tokens), label: L.s("usage.col.tokens"))
            StatBlock(Format.tokens(r.total.input), label: L.s("usage.col.input"))
            StatBlock(Format.tokens(r.total.output), label: L.s("usage.col.output"))
            StatBlock(Format.tokens(r.total.cacheRead), label: L.s("usage.col.cacheRead"))
            StatBlock(Format.tokens(r.total.cacheWrite), label: L.s("usage.col.cacheWrite"))
            StatBlock("\(r.total.messages)", label: L.s("usage.col.messages"))
        }
        .accessibilityElement(children: .contain)
        .kitID("stat", "usage-totals")
    }

    @ViewBuilder private func tokens(_ r: UsageReport) -> some View {
        switch UsageLoadState.of(hasUsage: r.hasUsage, connection: connection, timedOut: timedOut) {
        case .loading:
            UsageSkeleton()
        case .failed:
            UsageFailed(retry: retry.map { run in { timedOut = false; attempt += 1; run() } })
        case .empty:
            EmptyState(.usage, title: L.s("usage.none.title"), message: L.s("usage.none.message"))
        case .ready:
            if let scan = r.scan, scan.state == .scanning {
                InlineNote(L.f("usage.scanning", scan.filesDone, scan.filesTotal), icon: .refresh)
            }
            UsageHero(model: model, report: r)
            totals(r)
            if r.projects.isEmpty && r.detail?.projectRows.isEmpty != false {
                InlineNote(L.s("usage.emptyPeriod"))
            } else {
                UsageModelsCard(model: model, report: r)
                UsageProjectTable(model: model, rows: r.detail?.projectRows ?? [], openPicker: { picker = true })
            }
            KitText(L.s("usage.note"), .caption, tone: .tertiary, lines: 2)
        }
    }
}
