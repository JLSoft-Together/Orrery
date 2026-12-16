import SwiftUI
import OrreryBridge
import OrreryUI

public struct GraphSegment: Sendable, Equatable {
    public var x0: CGFloat
    public var y0: CGFloat
    public var x1: CGFloat
    public var y1: CGFloat
    public var color: Int

    public var straight: Bool { x0 == x1 }
}

public enum GraphCellLayout {
    public static let lane: CGFloat = 12
    public static let pad: CGFloat = 8
    public static let maxLanes = 30
    public static let dotRadius: CGFloat = 3.5
    public static let stroke: CGFloat = 1.5

    public static func x(_ index: Int) -> CGFloat { pad + CGFloat(min(max(index, 0), maxLanes - 1)) * lane }

    public static func width(lanes: Int) -> CGFloat { pad * 2 + CGFloat(min(max(lanes, 1), maxLanes) - 1) * lane }

    public static func dot(_ row: GitGraphRow, height: CGFloat) -> CGPoint { CGPoint(x: x(row.lane), y: height / 2) }

    public static func segments(_ row: GitGraphRow, height: CGFloat) -> [GraphSegment] {
        var seen = Set<String>()
        var out: [GraphSegment] = []
        for e in row.edges {
            let top = e.half == "top"
            let y0 = top ? 0 : height / 2
            let y1 = top ? height / 2 : height
            let x0 = x(e.from)
            let x1 = x(e.to)
            let key = "\(x0)|\(x1)|\(e.half)|\(e.color % 8)"
            if !seen.insert(key).inserted { continue }
            out.append(GraphSegment(x0: x0, y0: y0, x1: x1, y1: y1, color: e.color))
        }
        return out
    }

    public static func color(_ index: Int, _ t: TokensDto) -> Color {
        switch ((index % 8) + 8) % 8 {
        case 0: t.model1Color
        case 1: t.model2Color
        case 2: t.model3Color
        case 3: t.model4Color
        case 4: t.model5Color
        case 5: t.model6Color
        case 6: t.model7Color
        default: t.model8Color
        }
    }
}

struct GitGraphCell: View {
    @Environment(ThemeStore.self) private var theme
    let row: GitGraphRow
    let lanes: Int
    let head: Bool
    let height: CGFloat

    var body: some View {
        let t = theme.tokens
        let p = theme.palette
        Canvas { ctx, _ in
            for s in GraphCellLayout.segments(row, height: height) {
                var path = Path()
                path.move(to: CGPoint(x: s.x0, y: s.y0))
                if s.straight {
                    path.addLine(to: CGPoint(x: s.x1, y: s.y1))
                } else {
                    let mid = (s.y0 + s.y1) / 2
                    path.addCurve(to: CGPoint(x: s.x1, y: s.y1), control1: CGPoint(x: s.x0, y: mid), control2: CGPoint(x: s.x1, y: mid))
                }
                ctx.stroke(path, with: .color(GraphCellLayout.color(s.color, t)), style: StrokeStyle(lineWidth: GraphCellLayout.stroke, lineCap: .round))
            }
            let c = GraphCellLayout.dot(row, height: height)
            let r = GraphCellLayout.dotRadius
            let rect = CGRect(x: c.x - r, y: c.y - r, width: r * 2, height: r * 2)
            let ring = GraphCellLayout.color(row.color, t)
            ctx.fill(Path(ellipseIn: rect), with: .color(head ? p.surface.color : ring))
            ctx.stroke(Path(ellipseIn: rect), with: .color(ring), lineWidth: GraphCellLayout.stroke)
        }
        .frame(width: GraphCellLayout.width(lanes: lanes), height: height)
        .accessibilityHidden(true)
    }
}
