import SwiftUI
import OrreryBridge

public enum GaugeTone {
    public static func tone(_ level: GaugeLevelDto) -> Tone {
        switch level {
        case .ok: .status(.done)
        case .warn: .status(.waiting)
        case .crit: .status(.error)
        }
    }

    public static func labelKey(_ level: GaugeLevelDto) -> String {
        switch level {
        case .ok: "kit.gauge.ok"
        case .warn: "kit.gauge.warn"
        case .crit: "kit.gauge.crit"
        }
    }
}

public struct KitSparkline: View {
    @Environment(ThemeStore.self) private var theme
    let name: String
    let points: [PtDto]
    let width: CGFloat
    let height: CGFloat

    public init(name: String, values: [Double], width: CGFloat, height: CGFloat) {
        self.name = name
        self.width = width
        self.height = height
        points = KitGeomBridge.sparkline(values, width: width, height: height)
    }

    public var body: some View {
        let color = ChartModel.color(theme.palette, 0).color
        let pts = points
        return Canvas { ctx, _ in
            var path = Path()
            for (i, p) in pts.enumerated() {
                i == 0 ? path.move(to: CGPoint(x: p.x, y: p.y)) : path.addLine(to: CGPoint(x: p.x, y: p.y))
            }
            ctx.stroke(path, with: .color(color), style: StrokeStyle(lineWidth: 1.5, lineCap: .round, lineJoin: .round))
        }
        .frame(width: width, height: height)
        .accessibilityElement()
        .accessibilityLabel(L.s("kit.sparkline.label"))
        .accessibilityValue(L.f("kit.sparkline.value", points.count))
        .kitID("sparkline", name)
    }
}

public struct KitGauge: View {
    @Environment(ThemeStore.self) private var theme
    let name: String
    let geom: GaugeGeomDto
    let width: CGFloat

    public init(name: String, value: Double, max: Double, width: CGFloat) {
        self.name = name
        self.width = width
        geom = KitGeomBridge.gauge(value: value, max: max, width: width, height: Size.meterHeight)
    }

    public var body: some View {
        let p = theme.palette
        return ZStack(alignment: .leading) {
            Capsule().fill(p.line2.color)
            Capsule()
                .fill(GaugeTone.tone(geom.level).rgba(p).color)
                .frame(width: geom.fill.w)
                .kitID("gauge", name, part: "fill")
        }
        .frame(width: width, height: Size.meterHeight)
        .clipShape(Capsule())
        .accessibilityElement()
        .accessibilityLabel(L.s("kit.gauge.label"))
        .accessibilityValue("\(Int((geom.ratio * 100).rounded()))% \(L.s(GaugeTone.labelKey(geom.level)))")
        .kitID("gauge", name)
    }
}

public struct KitHeatmap: View {
    @Environment(ThemeStore.self) private var theme
    let name: String
    let cells: [HeatCellDto]
    let size: CGSize

    public init(name: String, values: [Double], columns: Int) {
        self.name = name
        let cell = Double(Size.heatCell)
        cells = KitGeomBridge.heatmap(values, columns: columns, cell: cell, gap: 2)
        size = KitGeomBridge.heatmapSize(count: values.count, columns: columns, cell: cell, gap: 2)
    }

    public var body: some View {
        let p = theme.palette
        let cells = cells
        return Canvas { ctx, _ in
            for c in cells {
                let r = CGRect(x: c.rect.x, y: c.rect.y, width: c.rect.w, height: c.rect.h)
                ctx.fill(Path(roundedRect: r, cornerRadius: Radius.tag / 3, style: .continuous), with: .color(HeatCell.fill(level: Int(c.level), palette: p).color))
            }
        }
        .frame(width: size.width, height: size.height)
        .accessibilityElement()
        .accessibilityLabel(L.s("kit.heatmap.label"))
        .accessibilityValue(L.f("kit.heatmap.value", cells.count, cells.filter { $0.level > 0 }.count))
        .kitID("heatmap", name)
    }
}
