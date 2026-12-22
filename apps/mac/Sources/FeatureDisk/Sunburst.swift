import Foundation

public struct SunWedge: Sendable, Equatable {
    public var ring: Int
    public var a0: Double
    public var a1: Double
    public var span: Double { a1 - a0 }
}

public struct SunItem: Sendable, Equatable, Identifiable {
    public var entry: DiskEntry
    public var wedge: SunWedge
    public var share: Double
    public var id: String { "\(wedge.ring):\(entry.path)" }
}

public enum Sunburst {
    public static let minAngle = 0.012
    public static let hole = 0.22
    public static let rings = 2
    public static let kidsTop = 6
    public static let kidsLimit = 24
    public static let rootMax = 60
    public static let legendMax = 8

    private static func positive(_ sizes: [Double]) -> Double {
        sizes.filter { $0.isFinite && $0 > 0 }.reduce(0, +)
    }

    static func spread(_ sizes: [Double], total: Double, a0: Double, a1: Double, ring: Int) -> [(index: Int, wedge: SunWedge)] {
        guard total > 0, a1 > a0 else { return [] }
        let span = a1 - a0
        var at = a0
        var out: [(index: Int, wedge: SunWedge)] = []
        for (i, s) in sizes.enumerated() where s.isFinite && s > 0 {
            let w = min(span * s / total, a1 - at)
            if w <= 0 { break }
            if w >= minAngle { out.append((i, SunWedge(ring: ring, a0: at, a1: at + w))) }
            at += w
        }
        return out
    }

    static func rootRing(_ sizes: [Double]) -> [(index: Int, wedge: SunWedge)] {
        spread(sizes, total: positive(sizes), a0: 0, a1: 2 * .pi, ring: 0)
    }

    static func childRing(_ parent: SunWedge, parentSize: Double, sizes: [Double]) -> [(index: Int, wedge: SunWedge)] {
        spread(sizes, total: max(parentSize, positive(sizes)), a0: parent.a0, a1: parent.a1, ring: parent.ring + 1)
    }

    public static func build(_ items: [DiskEntry], kids: [String: [DiskEntry]]) -> [SunItem] {
        let top = Array(items.prefix(rootMax))
        let total = positive(top.map(\.size))
        var out: [SunItem] = []
        for (i, w) in rootRing(top.map(\.size)) {
            let e = top[i]
            out.append(SunItem(entry: e, wedge: w, share: e.size / total))
            guard e.dir, let list = kids[e.path] else { continue }
            for (j, kw) in childRing(w, parentSize: e.size, sizes: list.map(\.size)) {
                out.append(SunItem(entry: list[j], wedge: kw, share: list[j].size / total))
            }
        }
        return out
    }

    public static func ringBounds(_ ring: Int, rings: Int) -> (lo: Double, hi: Double) {
        let w = (1 - hole) / Double(max(rings, 1))
        return (hole + w * Double(ring), hole + w * Double(ring + 1))
    }

    public static func hit(_ wedges: [SunWedge], rings: Int, dx: Double, dy: Double) -> Int? {
        let r = (dx * dx + dy * dy).squareRoot()
        guard r <= 1, r >= hole, rings > 0 else { return nil }
        let ring = min(Int((r - hole) / ((1 - hole) / Double(rings))), rings - 1)
        var angle = atan2(dx, -dy)
        if angle < 0 { angle += 2 * .pi }
        return wedges.firstIndex { $0.ring == ring && angle >= $0.a0 && angle < $0.a1 }
    }
}
