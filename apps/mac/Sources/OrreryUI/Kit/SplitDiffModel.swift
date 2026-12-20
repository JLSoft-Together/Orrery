import SwiftUI
import OrreryBridge

public enum SplitDiffMetrics {
    public static let rowHeight: CGFloat = Dim.CodeView.row
    public static let connectorWidth: CGFloat = 40
    public static let rulerWidth: CGFloat = 8
    public static let headHeight: CGFloat = Dim.CodeView.row + Space.xs
}

public enum SplitSync {
    public static func target(fromLeft: Bool, offset: Double, viewport: Double, frags: [SplitFrag], leftRows: Int, rightRows: Int, lineHeight: Double = Double(SplitDiffMetrics.rowHeight)) -> Double {
        let row = DiffCore.midRow(scrollTop: offset, clientHeight: viewport, lineHeight: lineHeight)
        let mapped = DiffCore.mapRow(row, frags: frags, fromLeft: fromLeft)
        let top = DiffCore.scrollTop(forRow: mapped, lineHeight: lineHeight, clientHeight: viewport)
        return clamp(top, rows: fromLeft ? rightRows : leftRows, viewport: viewport, lineHeight: lineHeight)
    }

    public static func blockTop(_ frag: SplitFrag, left: Bool, viewport: Double, rows: Int, lineHeight: Double = Double(SplitDiffMetrics.rowHeight)) -> Double {
        let start = Double(left ? frag.l1Start : frag.l2Start)
        let end = Double(left ? frag.l1End : frag.l2End)
        let top = DiffCore.scrollTop(forRow: (start + end) / 2, lineHeight: lineHeight, clientHeight: viewport)
        return clamp(top, rows: rows, viewport: viewport, lineHeight: lineHeight)
    }

    public static func clamp(_ top: Double, rows: Int, viewport: Double, lineHeight: Double) -> Double {
        min(max(top, 0), max(Double(rows) * lineHeight - viewport, 0))
    }
}

public enum SplitHit {
    public static func frag(atY y: Double, frags: [SplitFrag], top1: Double, top2: Double, lineHeight: Double = Double(SplitDiffMetrics.rowHeight)) -> SplitFrag? {
        frags.first { f in
            let lo = min(Double(f.l1Start) * lineHeight - top1, Double(f.l2Start) * lineHeight - top2)
            let hi = max(Double(f.l1End) * lineHeight - top1, Double(f.l2End) * lineHeight - top2)
            return y >= lo && y <= max(hi, lo + lineHeight)
        }
    }
}

public enum SvgPath {
    public static func parse(_ d: String) -> Path {
        var path = Path()
        var tokens: [String] = []
        var current = ""
        for ch in d {
            if ch.isLetter {
                if !current.isEmpty { tokens.append(current); current = "" }
                tokens.append(String(ch))
            } else if ch == " " || ch == "," {
                if !current.isEmpty { tokens.append(current); current = "" }
            } else {
                current.append(ch)
            }
        }
        if !current.isEmpty { tokens.append(current) }
        var i = 0
        func num() -> CGFloat {
            defer { i += 1 }
            return i < tokens.count ? CGFloat(Double(tokens[i]) ?? 0) : 0
        }
        while i < tokens.count {
            let cmd = tokens[i]
            i += 1
            switch cmd {
            case "M": path.move(to: CGPoint(x: num(), y: num()))
            case "L": path.addLine(to: CGPoint(x: num(), y: num()))
            case "C":
                let c1 = CGPoint(x: num(), y: num()), c2 = CGPoint(x: num(), y: num()), p = CGPoint(x: num(), y: num())
                path.addCurve(to: p, control1: c1, control2: c2)
            case "Z": path.closeSubpath()
            default: break
            }
        }
        return path
    }
}

public struct RulerTick: Sendable, Equatable, Identifiable {
    public var id: Int
    public var kind: DiffBlockKind
    public var top: Double
    public var height: Double

    public static func make(_ frags: [SplitFrag], rows: Int) -> [RulerTick] {
        let n = Double(max(rows, 1))
        return frags.map { f in
            let start = Double(min(f.l1Start, f.l2Start)), end = Double(max(f.l1End, f.l2End, f.l2Start + 1))
            return RulerTick(id: f.block, kind: f.kind, top: start / n, height: max((end - start) / n, 0))
        }
    }
}

public enum SplitRowText {
    public static func line(_ row: SplitRow, id: Int, number: Int?) -> CodeLine {
        let tone: CodeLineTone = switch row.kind {
        case .added: .added
        case .removed: .removed
        case .note: .meta
        default: .plain
        }
        return CodeLine(id: id, gutter: number.map(String.init) ?? "", text: row.text, tone: tone, wordMarks: row.marks)
    }

    public static func number(_ row: SplitRow, left: Bool) -> Int? {
        left ? row.old : row.new
    }

    public static func copyText(_ rows: [SplitRow]) -> String {
        rows.filter { $0.kind == .context || $0.kind == .added || $0.kind == .removed }.map(\.text).joined(separator: "\n")
    }
}
