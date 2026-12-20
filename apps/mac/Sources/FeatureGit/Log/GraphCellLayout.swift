import SwiftUI
import OrreryBridge
import OrreryUI

public struct GraphSegment: Sendable, Equatable {
    public var x0: CGFloat
    public var y0: CGFloat
    public var x1: CGFloat
    public var y1: CGFloat
    public var color: Int
    public var top: Bool = false

    public var straight: Bool { x0 == x1 }

    public var radius: CGFloat { min(abs(x1 - x0), GraphCellLayout.lane, abs(y1 - y0)) }

    public enum Cmd: Sendable, Equatable {
        case move(CGFloat, CGFloat)
        case line(CGFloat, CGFloat)
        case corner(CGPoint, to: CGPoint, radius: CGFloat)
    }

    public var commands: [Cmd] {
        var out: [Cmd] = [.move(x0, y0)]
        if straight {
            out.append(.line(x1, y1))
            return out
        }
        let r = radius
        let dir: CGFloat = x1 > x0 ? 1 : -1
        if top {
            out.append(.line(x0, y1 - r))
            out.append(.corner(CGPoint(x: x0, y: y1), to: CGPoint(x: x1, y: y1), radius: r))
            out.append(.line(x1, y1))
        } else {
            out.append(.line(x1 - dir * r, y0))
            out.append(.corner(CGPoint(x: x1, y: y0), to: CGPoint(x: x1, y: y1), radius: r))
            out.append(.line(x1, y1))
        }
        return out
    }

    public var path: Path {
        var path = Path()
        for c in commands {
            switch c {
            case .move(let x, let y): path.move(to: CGPoint(x: x, y: y))
            case .line(let x, let y): path.addLine(to: CGPoint(x: x, y: y))
            case .corner(let at, let to, let r): path.addArc(tangent1End: at, tangent2End: to, radius: r)
            }
        }
        return path
    }
}

public enum GraphNode: Sendable, Equatable {
    case plain, head, merge

    public static func of(head: Bool, merge: Bool) -> GraphNode { head ? .head : merge ? .merge : .plain }

    public var radius: CGFloat {
        switch self {
        case .plain: Dim.GitLog.node
        case .head: Dim.GitLog.head
        case .merge: Dim.GitLog.merge
        }
    }

    public var innerRadius: CGFloat? {
        switch self {
        case .plain: nil
        case .head: Dim.GitLog.headDot
        case .merge: Dim.GitLog.mergeHole
        }
    }
}

public enum GraphCellLayout {
    public static let lane: CGFloat = Dim.GitLog.lane
    public static let pad: CGFloat = Dim.GitLane.pad
    public static let maxLanes = 30
    public static let dotRadius: CGFloat = Dim.GitLog.node
    public static let stroke: CGFloat = Dim.GitLog.stroke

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
            let key = "\(x0)|\(x1)|\(e.half)|\(Dim.GitLane.slot(e.color))"
            if !seen.insert(key).inserted { continue }
            out.append(GraphSegment(x0: x0, y0: y0, x1: x1, y1: y1, color: e.color, top: top))
        }
        return out
    }

    public static func color(_ index: Int, dark: Bool) -> Color {
        RGBA(Dim.GitLane.hex(index, dark: dark)).color
    }
}

struct GitGraphCell: View {
    @Environment(ThemeStore.self) private var theme
    let row: GitGraphRow
    let lanes: Int
    let head: Bool
    var merge = false
    let height: CGFloat

    var body: some View {
        let p = theme.palette
        let node = GraphNode.of(head: head, merge: merge)
        Canvas { ctx, _ in
            for s in GraphCellLayout.segments(row, height: height) {
                ctx.stroke(s.path, with: .color(GraphCellLayout.color(s.color, dark: p.isDark)), style: StrokeStyle(lineWidth: GraphCellLayout.stroke, lineCap: .round))
            }
            let c = GraphCellLayout.dot(row, height: height)
            let ring = GraphCellLayout.color(row.color, dark: p.isDark)
            func disc(_ r: CGFloat, _ color: Color) {
                ctx.fill(Path(ellipseIn: CGRect(x: c.x - r, y: c.y - r, width: r * 2, height: r * 2)), with: .color(color))
            }
            disc(node.radius, ring)
            if let inner = node.innerRadius { disc(inner, p.surface.color) }
        }
        .frame(width: GraphCellLayout.width(lanes: lanes), height: height)
        .accessibilityHidden(true)
    }
}
