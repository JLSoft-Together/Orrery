import SwiftUI
import OrreryBridge
import OrreryUI

public struct UsageView: View {
    @Bindable var model: UsageModel

    public init(model: UsageModel) {
        self.model = model
    }

    public var body: some View {
        let r = model.report
        VStack(spacing: 0) {
            PageHeader(.usage, title: L.s("usage.title")) {
                Spacer(minLength: Space.md)
                Segmented(UsagePeriod.allCases.map { ($0, L.s("usage.period.\($0.rawValue)")) }, selection: $model.period)
            }
            ScrollView(.vertical) {
                LazyVStack(alignment: .leading, spacing: Space.xl) {
                    HStack(alignment: .top, spacing: Space.lg) {
                        ForEach(r.quotas) { QuotaCard(data: $0) }
                    }
                    SectionLabel(L.s("usage.tokens"))
                    tokens(r)
                }
                .padding(Space.xxl)
            }
        }
        .elevation(.raised, surface: .surface)
    }

    private func costRow(_ c: UsageCosts) -> some View {
        HStack(spacing: Space.x4) {
            StatBlock(UsageMoney.text(c.total), label: L.s("usage.col.cost"))
            StatBlock(UsageMoney.text(c.today), label: L.s("usage.col.todayCost"))
            if let avg = c.dailyAverage { StatBlock(UsageMoney.text(avg), label: L.s("usage.col.dailyAverage")) }
        }
    }

    @ViewBuilder private func tokens(_ r: UsageReport) -> some View {
        if !r.hasUsage {
            EmptyState(.usage, title: L.s("usage.none.title"), message: L.s("usage.none.message"))
        } else {
            if let scan = r.scan, scan.state == .scanning {
                InlineNote(L.f("usage.scanning", scan.filesDone, scan.filesTotal), icon: .refresh)
            }
            if let c = r.costs { costRow(c) }
            HStack(spacing: Space.x4) {
                StatBlock(Format.tokens(r.total.tokens), label: L.s("usage.col.tokens"))
                StatBlock(Format.tokens(r.total.input), label: L.s("usage.col.input"))
                StatBlock(Format.tokens(r.total.output), label: L.s("usage.col.output"))
                StatBlock(Format.tokens(r.total.cacheRead), label: L.s("usage.col.cacheRead"))
                StatBlock(Format.tokens(r.total.cacheWrite), label: L.s("usage.col.cacheWrite"))
                StatBlock("\(r.total.messages)", label: L.s("usage.col.messages"))
            }
            if r.projects.isEmpty {
                InlineNote(L.s("usage.emptyPeriod"))
            } else {
                UsageTable(title: L.s("usage.projects"), rows: r.projects, icon: .folder)
                UsageTable(title: L.s("usage.models"), rows: r.models, icon: .model)
            }
            KitText(L.s("usage.note"), .caption, tone: .tertiary, lines: 2)
        }
    }
}

struct QuotaCard: View {
    let data: QuotaCardData

    var body: some View {
        Card(spacing: Space.sm) {
            HStack(spacing: Space.sm) {
                KitIcon(Icon.provider(data.provider), size: .md, tone: data.provider.tone)
                KitText(L.s("launch.agent.\(data.provider.rawValue)"), .bodyStrong)
                if let plan = data.plan { Tag(plan) }
                Spacer(minLength: 0)
                if let u = data.updated { KitText(L.f("usage.updated", u), .caption, tone: .tertiary) }
            }
            if data.windows.isEmpty {
                KitText(L.s("usage.quota.none"), .small, tone: .tertiary, lines: 2)
            } else {
                ForEach(data.windows) { QuotaWindowView(row: $0) }
            }
        }
        .frame(maxWidth: .infinity)
    }
}

struct QuotaWindowView: View {
    let row: QuotaWindowRow

    var body: some View {
        let tone: Tone = switch row.level {
        case .ok: .status(.done)
        case .warn: .status(.waiting)
        case .critical: .status(.error)
        }
        VStack(alignment: .leading, spacing: Space.xxs) {
            HStack(spacing: Space.sm) {
                KitText(L.s("usage.window.\(row.id)"), .small, tone: .secondary)
                Meter(fraction: row.usedPct / 100, tone: tone, width: Size.quotaMeter)
                KitIcon(row.level == .ok ? .done : .waiting, size: .sm, tone: tone)
                KitText(String(Int(row.usedPct.rounded())) + "%", .smallStrong, tone: tone).monospacedDigit()
                KitText(L.s("usage.level.\(String(describing: row.level))"), .caption, tone: tone)
            }
            HStack(spacing: Space.md) {
                if let r = row.resetsIn { KitText(L.f("usage.resetsIn", r, Format.clock(row.resetsAt)), .caption, tone: .tertiary) }
                if let f = row.fullIn {
                    KitText(L.f(row.fullBeforeReset ? "usage.fullBeforeReset" : "usage.fullIn", f), .caption, tone: row.fullBeforeReset ? .status(.error) : .tertiary)
                }
            }
        }
        .accessibilityElement(children: .combine)
    }
}

struct UsageTable: View {
    let title: String
    let rows: [UsageRow]
    let icon: Icon

    var body: some View {
        Card(spacing: 0) {
            HStack(spacing: Space.sm) {
                KitText(title, .smallStrong, tone: .secondary).frame(maxWidth: .infinity, alignment: .leading)
                ForEach(["tokens", "input", "output", "cacheRead", "messages"], id: \.self) { col in
                    KitText(L.s("usage.col.\(col)"), .caption, tone: .tertiary).frame(width: Size.statColumn, alignment: .trailing)
                }
            }
            .frame(height: Size.row)
            Hairline()
            LazyVStack(spacing: 0) {
                ForEach(rows) { r in
                    HStack(spacing: Space.sm) {
                        HStack(spacing: Space.sm) {
                            KitIcon(icon, size: .sm, tone: .tertiary)
                            KitText(r.name, .small)
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .help(r.path ?? r.id)
                        ForEach(Array([r.tokens, r.input, r.output, r.cacheRead].enumerated()), id: \.offset) { _, v in
                            KitText(Format.tokens(v), .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .trailing)
                        }
                        KitText(String(r.messages), .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .trailing)
                    }
                    .frame(height: Size.row)
                    .accessibilityElement(children: .combine)
                }
            }
        }
    }
}
