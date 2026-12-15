import Foundation

public struct TreemapTile: Sendable, Equatable {
    public var index: Int
    public var x: Double
    public var y: Double
    public var w: Double
    public var h: Double
}

public enum Treemap {
    public static let maxTiles = 2000

    private static func worst(_ row: ArraySlice<Double>, _ side: Double) -> Double {
        let sum = row.reduce(0, +)
        guard sum > 0, side > 0, let mx = row.max(), let mn = row.min() else { return .infinity }
        let s2 = side * side
        return max(s2 * mx / (sum * sum), sum * sum / (s2 * mn))
    }

    public static func layout(_ sizes: [Double], width: Double, height: Double) -> [TreemapTile] {
        var items = sizes.enumerated().filter { $0.element.isFinite && $0.element > 0 }.map { (index: $0.offset, size: $0.element) }
        items.sort { $0.size != $1.size ? $0.size > $1.size : $0.index < $1.index }
        if items.count > maxTiles { items = Array(items.prefix(maxTiles)) }
        let total = items.reduce(0) { $0 + $1.size }
        guard total > 0, width > 0, height > 0 else { return [] }
        let scale = width * height / total
        let areas = items.map { (index: $0.index, area: $0.size * scale) }
        let values = areas.map(\.area)
        var (x, y, w, h) = (0.0, 0.0, width, height)
        var out: [TreemapTile] = []
        out.reserveCapacity(areas.count)
        var start = 0
        while start < areas.count {
            let side = min(w, h)
            var end = start + 1
            while end < areas.count && worst(values[start...end], side) <= worst(values[start..<end], side) { end += 1 }
            let row = areas[start..<end]
            let sum = row.reduce(0) { $0 + $1.area }
            if w >= h {
                let cw = sum / h
                var cy = y
                for r in row {
                    let ch = r.area / cw
                    out.append(TreemapTile(index: r.index, x: x, y: cy, w: cw, h: ch))
                    cy += ch
                }
                x += cw
                w -= cw
            } else {
                let ch = sum / w
                var cx = x
                for r in row {
                    let cw = r.area / ch
                    out.append(TreemapTile(index: r.index, x: cx, y: y, w: cw, h: ch))
                    cx += cw
                }
                y += ch
                h -= ch
            }
            start = end
        }
        return out
    }

    public static func hit(_ tiles: [TreemapTile], x: Double, y: Double) -> Int? {
        tiles.first { x >= $0.x && x < $0.x + $0.w && y >= $0.y && y < $0.y + $0.h }?.index
    }
}
