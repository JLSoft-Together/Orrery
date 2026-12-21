import SwiftUI
import OrreryBridge
import OrreryUI

struct UsageDailyChart: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hover: Int?
    @FocusState private var focused: Bool
    let days: [CoreUsageDay]
    let series: [String]
    let selected: String?
    let metric: UsageMetric
    let pick: (String) -> Void

    static let height: CGFloat = 168

    var body: some View {
        GeometryReader { geo in
            let model = chartModel(width: max(geo.size.width, 120))
            let g = model.geom
            let p = theme.palette
            ZStack(alignment: .topLeading) {
                Canvas { ctx, _ in draw(ctx, g, p) }
                ForEach(Array(g.yTicks.enumerated()), id: \.offset) { _, t in
                    KitText(t.label, .caption, tone: .tertiary).frame(width: g.plot.x - 4, alignment: .trailing).position(x: (g.plot.x - 4) / 2, y: t.y)
                }
                ForEach(Array(g.xLabels.enumerated()), id: \.offset) { _, l in
                    KitText(l.text, .caption, tone: .tertiary).frame(width: UsageMetrics.xLabelWidth).position(x: l.x, y: g.plot.y + g.plot.h + 12)
                }
                if let i = hover, i < days.count, i < g.xCenters.count {
                    tooltip(days[i]).position(x: min(max(g.xCenters[i], 90), max(geo.size.width - 90, 90)), y: 36)
                }
            }
            .contentShape(Rectangle())
            .onContinuousHover { phase in
                switch phase {
                case .active(let pt): hover = model.hit(x: pt.x)
                case .ended: hover = nil
                }
            }
            .gesture(SpatialTapGesture().onEnded { e in
                if let i = model.hit(x: e.location.x), i < days.count { pick(days[i].day) }
            })
            .focusable()
            .focused($focused)
            .focusEffectDisabled()
            .onKeyPress(.leftArrow) { step(-1) }
            .onKeyPress(.rightArrow) { step(1) }
            .onKeyPress(.home) { jump(first: true) }
            .onKeyPress(.end) { jump(first: false) }
            .overlay {
                if focused { RoundedRectangle(cornerRadius: Radius.tag, style: .continuous).strokeBorder(p.accent.color, lineWidth: Size.focusRing) }
            }
            .accessibilityElement()
            .accessibilityLabel(L.s("usage.chart.label"))
            .accessibilityValue(summary(model))
            .accessibilityHint(L.s("usage.chart.hint"))
            .accessibilityAdjustableAction { dir in _ = step(dir == .increment ? 1 : -1) }
            .kitID("chart", "usage-daily")
        }
        .frame(height: Self.height)
    }

    private func chartModel(width: CGFloat) -> ChartModel {
        let spec = KitChartSpec(
            width: width, height: Self.height, pad: ChartPad(left: 48, right: 8, top: 8, bottom: 22), kind: .bar, stacked: true, maxXLabels: 8,
            categories: days.map { UsageText.day($0.day) }, series: series.map { s in days.map { $0.value(s) } }
        )
        return ChartModel(spec: spec, names: series.map { L.s("usage.series.\($0)") })
    }

    private func draw(_ ctx: GraphicsContext, _ g: ChartGeomDto, _ p: Palette) {
        for t in g.yTicks {
            ctx.fill(Path(CGRect(x: g.plot.x, y: t.y, width: g.plot.w, height: Size.seam)), with: .color(p.line.color))
        }
        if let day = selected, let i = days.firstIndex(where: { $0.day == day }), i < g.xCenters.count {
            let w = max(g.plot.w / Double(max(days.count, 1)), 4)
            ctx.fill(Path(CGRect(x: g.xCenters[i] - w / 2, y: g.plot.y, width: w, height: g.plot.h)), with: .color(p.accent.with(alpha: 0.16).color))
        }
        for (si, rects) in g.bars.enumerated() where si < series.count {
            let color = ChartModel.color(p, UsageSeries.index(series[si])).color
            for r in rects where r.h > 0 {
                ctx.fill(Path(roundedRect: CGRect(x: r.x, y: r.y, width: r.w, height: r.h), cornerRadius: 2), with: .color(color))
            }
        }
        if let i = hover, i < g.xCenters.count {
            ctx.fill(Path(CGRect(x: g.xCenters[i], y: g.plot.y, width: Size.seam, height: g.plot.h)), with: .color(p.line2.color))
        }
    }

    private func tooltip(_ d: CoreUsageDay) -> some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            KitText(d.day, .smallStrong)
            ForEach(series, id: \.self) { s in
                HStack(spacing: Space.sm) {
                    Circle().fill(ChartModel.color(theme.palette, UsageSeries.index(s)).color).frame(width: Size.dot, height: Size.dot)
                    KitText(L.s("usage.series.\(s)"), .caption, tone: .secondary)
                    Spacer(minLength: Space.md)
                    KitText(UsageText.value(d.value(s), metric: metric), .monoSmall, tone: .secondary)
                }
            }
            HStack {
                KitText(L.s("usage.total"), .caption, tone: .tertiary)
                Spacer(minLength: Space.md)
                KitText(UsageText.value(d.total, metric: metric), .monoSmall)
            }
        }
        .padding(Space.md)
        .frame(width: UsageMetrics.tooltipWidth)
        .elevation(.floating, surface: .raised, radius: Radius.card)
        .allowsHitTesting(false)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.updatesFrequently)
        .kitID("tooltip", "usage-daily")
    }

    private func summary(_ model: ChartModel) -> String {
        (selected.map { L.f("usage.chart.selected", $0) + " " } ?? "") + model.summary
    }

    private func jump(first: Bool) -> KeyPress.Result {
        guard let target = first ? days.first : days.last else { return .ignored }
        if target.day != selected { pick(target.day) }
        return .handled
    }

    private func step(_ delta: Int) -> KeyPress.Result {
        guard !days.isEmpty else { return .ignored }
        let current = selected.flatMap { s in days.firstIndex { $0.day == s } } ?? (delta > 0 ? -1 : days.count)
        let next = min(max(current + delta, 0), days.count - 1)
        if days[next].day != selected { pick(days[next].day) }
        return .handled
    }
}
