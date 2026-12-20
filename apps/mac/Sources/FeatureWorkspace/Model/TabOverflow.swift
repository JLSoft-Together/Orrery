import CoreGraphics

public struct TabOverflow: Equatable, Sendable {
    public var visible: [Int]
    public var hidden: [Int]

    public var isOverflowing: Bool { !hidden.isEmpty }

    public static func plan(count: Int, active: Int?, width: CGFloat, minTab: CGFloat, gap: CGFloat, chip: CGFloat) -> TabOverflow {
        let all = Array(0..<max(count, 0))
        guard count > 0, width > 0 else { return TabOverflow(visible: all, hidden: []) }
        let unit = minTab + gap
        if CGFloat(count) * unit - gap <= width { return TabOverflow(visible: all, hidden: []) }
        let capacity = max(1, Int(((width - chip - gap) + gap) / unit))
        var start = 0
        if let active, all.contains(active), active >= capacity { start = active - capacity + 1 }
        let visible = Array(all[start..<min(start + capacity, count)])
        let shown = Set(visible)
        return TabOverflow(visible: visible, hidden: all.filter { !shown.contains($0) })
    }
}
