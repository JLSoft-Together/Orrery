import SwiftUI
import OrreryBridge
import OrreryUI

struct UsageHero: View {
    @Environment(ThemeStore.self) private var theme
    @Bindable var model: UsageModel
    let report: UsageReport
    @State private var showTable = false

    var body: some View {
        let detail = report.detail ?? CoreUsageDetail()
        Card(spacing: Space.lg) {
            HStack(alignment: .firstTextBaseline, spacing: Space.lg) {
                VStack(alignment: .leading, spacing: Space.xxs) {
                    KitText(UsageText.value(report.heroTotal, metric: model.metric), .title).monospacedDigit().kitID("stat", "usage-hero-total")
                    KitText(heroLabel, .caption, tone: .tertiary)
                }
                change(detail)
                if model.metric == .cost, detail.unpriced > 0 {
                    ToneChip(L.f("usage.unpricedCount", detail.unpriced), icon: .info, tone: .status(.waiting))
                }
                Spacer(minLength: Space.md)
                if report.selectedDay != nil {
                    KitButton(L.s("usage.clearDay"), icon: .close, variant: .ghost, id: "usage-clear-day") { model.selectedDay = nil }
                }
                IconButton(showTable ? .grid : .list, label: L.s(showTable ? "usage.showChart" : "usage.showTable"), id: "usage-table-toggle") { showTable.toggle() }
            }
            .accessibilityElement(children: .contain)
            .kitID("card", "usage-hero")
            seriesChips
            if showTable {
                dayTable(detail)
            } else if detail.daily.contains(where: { $0.total != 0 }) {
                UsageDailyChart(
                    days: detail.daily, series: detail.visibleSeries, selected: report.selectedDay, metric: model.metric,
                    pick: { model.pickDay($0) }
                )
            }
        }
    }

    private var heroLabel: String {
        if let d = report.selectedDay { return L.f("usage.hero.day", d) }
        return L.s(model.metric == .cost ? "usage.hero.cost" : "usage.hero.tokens")
    }

    @ViewBuilder private func change(_ d: CoreUsageDetail) -> some View {
        if let prev = d.previous, let c = UsageMath.change(current: report.heroTotal, previous: prev.value), report.selectedDay == nil {
            let up = c > 0
            HStack(spacing: Space.xs) {
                KitIcon(c == 0 ? .minus : up ? .up : .down, size: .sm, tone: up ? .status(.waiting) : .status(.done))
                KitText(UsageText.percent(c), .smallStrong, tone: up ? .status(.waiting) : .status(.done)).monospacedDigit()
                KitText(L.s("usage.vsPrevious"), .caption, tone: .tertiary)
            }
            .accessibilityElement(children: .combine)
            .kitID("badge", "usage-change")
        }
    }

    private var seriesChips: some View {
        HStack(spacing: Space.md) {
            ForEach(UsageSeries.all, id: \.self) { key in
                let on = !model.hidden.contains(key)
                HStack(spacing: Space.xs) {
                    Circle().fill(ChartModel.color(theme.palette, UsageSeries.index(key)).color).frame(width: Size.dot, height: Size.dot).accessibilityHidden(true)
                    FilterChip(L.s("usage.series.\(key)"), selected: on) { model.toggleSeries(key) }.kitID("chip", "usage-series-\(key)")
                }
            }
        }
        .accessibilityElement(children: .contain)
    }

    private func dayTable(_ d: CoreUsageDetail) -> some View {
        VStack(spacing: 0) {
            HStack(spacing: Space.sm) {
                KitText(L.s("usage.col.day"), .caption, tone: .tertiary).frame(width: Size.statColumn, alignment: .leading)
                ForEach(d.visibleSeries, id: \.self) { s in
                    KitText(L.s("usage.series.\(s)"), .caption, tone: .tertiary).frame(maxWidth: .infinity, alignment: .trailing)
                }
                KitText(L.s("usage.total"), .caption, tone: .tertiary).frame(maxWidth: .infinity, alignment: .trailing)
            }
            .frame(height: Size.row)
            Hairline()
            KitBigList(Array(d.daily.reversed()), name: "usage-days", spacing: 0, scrolls: false, maxHeight: 320) { row in
                HStack(spacing: Space.sm) {
                    KitText(row.day, .monoSmall, tone: .secondary).frame(width: Size.statColumn, alignment: .leading)
                    ForEach(d.visibleSeries, id: \.self) { s in
                        KitText(UsageText.value(row.value(s), metric: model.metric), .monoSmall, tone: .secondary).frame(maxWidth: .infinity, alignment: .trailing)
                    }
                    KitText(UsageText.value(row.total, metric: model.metric), .monoSmall).frame(maxWidth: .infinity, alignment: .trailing)
                }
                .frame(height: Size.row)
                .accessibilityElement(children: .combine)
            }
        }
        .kitID("table", "usage-days")
    }
}
