import SwiftUI
import OrreryBridge

public enum ChartKind: Sendable, Equatable {
    case line, area, bar

    var dto: ChartKindDto {
        switch self {
        case .line: .line
        case .area: .area
        case .bar: .bar
        }
    }
}

public struct ChartPad: Sendable, Equatable {
    public var left: Double, right: Double, top: Double, bottom: Double

    public init(left: Double = 32, right: Double = 8, top: Double = 8, bottom: Double = 20) {
        self.left = left
        self.right = right
        self.top = top
        self.bottom = bottom
    }
}

public struct KitChartSpec: Sendable, Equatable {
    public var width: Double
    public var height: Double
    public var pad: ChartPad
    public var kind: ChartKind
    public var stacked: Bool
    public var yTicks: Int
    public var maxXLabels: Int
    public var categories: [String]
    public var series: [[Double]]

    public init(width: Double, height: Double, pad: ChartPad = ChartPad(), kind: ChartKind = .line, stacked: Bool = false, yTicks: Int = 4, maxXLabels: Int = 6, categories: [String], series: [[Double]]) {
        self.width = width
        self.height = height
        self.pad = pad
        self.kind = kind
        self.stacked = stacked
        self.yTicks = yTicks
        self.maxXLabels = maxXLabels
        self.categories = categories
        self.series = series
    }

    var dto: ChartSpecDto {
        ChartSpecDto(
            width: width, height: height, padLeft: pad.left, padRight: pad.right, padTop: pad.top, padBottom: pad.bottom,
            kind: kind.dto, stacked: stacked, yTicks: UInt32(clamping: yTicks), maxXLabels: UInt32(clamping: maxXLabels),
            categories: categories, series: series
        )
    }
}

public struct ChartModel {
    public let spec: KitChartSpec
    public let names: [String]
    public let geom: ChartGeomDto
    let dto: ChartSpecDto

    public init(spec: KitChartSpec, names: [String]) {
        self.spec = spec
        self.names = names
        dto = spec.dto
        geom = KitGeomBridge.chartLayout(dto)
    }

    public func hit(x: Double) -> Int? { KitGeomBridge.chartHit(dto, x: x) }

    public var altRows: [AltRowDto] { KitGeomBridge.chartAlt(dto, names: names) }

    public var summary: String {
        altRows.map { "\($0.label) \($0.values.joined(separator: ", "))" }.joined(separator: "; ")
    }

    public static func color(_ p: Palette, _ i: Int) -> RGBA {
        [p.accent, p.working, p.waiting, p.done, p.error, p.idle][i % 6]
    }
}

public struct KitChart: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.shape) private var shape
    @State private var hover: Int?
    let name: String
    let model: ChartModel
    let showTable: Bool

    public init(name: String, spec: KitChartSpec, seriesNames: [String] = [], showTable: Bool = false) {
        self.name = name
        model = ChartModel(spec: spec, names: seriesNames)
        self.showTable = showTable
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            plot
            if showTable { table }
        }
        .kitID("chart", name)
    }

    private var plot: some View {
        let g = model.geom
        let p = theme.palette
        let kind = model.spec.kind
        return ZStack(alignment: .topLeading) {
            Canvas { ctx, _ in draw(ctx, g, kind, p) }
            ForEach(Array(g.yTicks.enumerated()), id: \.offset) { _, t in
                KitText(t.label, .caption, tone: .tertiary)
                    .frame(width: g.plot.x - 4, alignment: .trailing)
                    .position(x: (g.plot.x - 4) / 2, y: t.y)
            }
            ForEach(Array(g.xLabels.enumerated()), id: \.offset) { _, l in
                KitText(l.text, .caption, tone: .tertiary)
                    .frame(width: 40)
                    .position(x: l.x, y: g.plot.y + g.plot.h + 12)
            }
        }
        .frame(width: model.spec.width, height: model.spec.height)
        .contentShape(Rectangle())
        .onContinuousHover { phase in
            switch phase {
            case .active(let pt): hover = model.hit(x: pt.x)
            case .ended: hover = nil
            }
        }
        .accessibilityElement()
        .accessibilityLabel(L.s("kit.chart.label"))
        .accessibilityValue(model.summary)
        .kitID("chart", name, part: "plot")
    }

    private func draw(_ ctx: GraphicsContext, _ g: ChartGeomDto, _ kind: ChartKind, _ p: Palette) {
        for t in g.yTicks {
            ctx.fill(Path(CGRect(x: g.plot.x, y: t.y, width: g.plot.w, height: Size.seam)), with: .color(p.line.color))
        }
        for (si, rects) in g.bars.enumerated() {
            for r in rects where r.h > 0 {
                ctx.fill(Path(roundedRect: CGRect(x: r.x, y: r.y, width: r.w, height: r.h), cornerRadius: 2), with: .color(ChartModel.color(p, si).color))
            }
        }
        for (si, poly) in g.areas.enumerated() {
            var path = Path()
            for (i, pt) in poly.enumerated() {
                i == 0 ? path.move(to: CGPoint(x: pt.x, y: pt.y)) : path.addLine(to: CGPoint(x: pt.x, y: pt.y))
            }
            path.closeSubpath()
            ctx.fill(path, with: .color(ChartModel.color(p, si).with(alpha: 0.18).color))
        }
        if kind != .bar {
            for (si, line) in g.lines.enumerated() {
                var path = Path()
                for (i, pt) in line.enumerated() {
                    i == 0 ? path.move(to: CGPoint(x: pt.x, y: pt.y)) : path.addLine(to: CGPoint(x: pt.x, y: pt.y))
                }
                ctx.stroke(path, with: .color(ChartModel.color(p, si).color), style: StrokeStyle(lineWidth: 1.5, lineCap: .round, lineJoin: .round))
            }
        }
        if let i = hover, i < g.xCenters.count {
            let x = g.xCenters[i]
            ctx.fill(Path(CGRect(x: x, y: g.plot.y, width: Size.seam, height: g.plot.h)), with: .color(p.line2.color))
            for (si, line) in g.lines.enumerated() where i < line.count {
                let c = CGPoint(x: line[i].x, y: line[i].y)
                ctx.fill(Path(ellipseIn: CGRect(x: c.x - 3, y: c.y - 3, width: 6, height: 6)), with: .color(ChartModel.color(p, si).color))
            }
        }
    }

    private var table: some View {
        let p = theme.palette
        return VStack(spacing: 0) {
            ForEach(Array(model.altRows.enumerated()), id: \.offset) { _, r in
                HStack(spacing: Space.lg) {
                    KitText(r.label, .caption, tone: .secondary).frame(width: 64, alignment: .leading)
                    ForEach(Array(r.values.enumerated()), id: \.offset) { _, v in KitText(v, .caption, tone: .secondary) }
                    Spacer(minLength: 0)
                }
                .padding(.horizontal, Space.md)
                .padding(.vertical, Space.xxs)
            }
        }
        .overlay(shape.control.strokeBorder(p.line.color, lineWidth: Size.seam))
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("kit.chart.table"))
        .kitID("chart", name, part: "table")
    }
}
