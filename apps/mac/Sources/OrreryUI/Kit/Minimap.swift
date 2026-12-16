import SwiftUI

public struct MinimapRow: Sendable, Equatable {
    public var length: Int
    public var tone: CodeLineTone

    public init(length: Int, tone: CodeLineTone = .plain) {
        self.length = length
        self.tone = tone
    }
}

public enum MinimapModel {
    public static let maxBands = 240
    public static let fullBarChars = 100

    public struct Band: Sendable, Equatable {
        public var first: Int
        public var count: Int
        public var weight: Double
        public var tone: CodeLineTone
    }

    public static func bands(_ rows: [MinimapRow], maxBands: Int = MinimapModel.maxBands) -> [Band] {
        guard !rows.isEmpty, maxBands > 0 else { return [] }
        let per = (rows.count + maxBands - 1) / maxBands
        var out: [Band] = []
        out.reserveCapacity(rows.count / per + 1)
        var i = 0
        while i < rows.count {
            let slice = rows[i..<min(i + per, rows.count)]
            let avg = Double(slice.reduce(0) { $0 + $1.length }) / Double(slice.count)
            let tone: CodeLineTone = slice.contains { $0.tone == .removed } ? .removed : slice.contains { $0.tone == .added } ? .added : .plain
            out.append(Band(first: i, count: slice.count, weight: min(avg / Double(fullBarChars), 1), tone: tone))
            i += per
        }
        return out
    }

    public static func fits(count: Int, rowHeight: CGFloat, viewportHeight: CGFloat) -> Bool {
        viewportHeight > 0 && CGFloat(count) * rowHeight <= viewportHeight
    }

    public static func line(atFraction f: Double, count: Int) -> Int {
        guard count > 0 else { return 0 }
        return min(max(Int(f * Double(count)), 0), count - 1)
    }

    public static func visible(top: Int, viewportHeight: CGFloat, rowHeight: CGFloat, count: Int) -> Range<Int> {
        guard count > 0, rowHeight > 0 else { return 0..<0 }
        let lo = min(max(top, 0), count - 1)
        let rows = max(Int((viewportHeight / rowHeight).rounded(.up)), 1)
        return lo..<min(lo + rows, count)
    }
}

public struct Minimap: View {
    public static let width: CGFloat = 56

    @Environment(ThemeStore.self) private var theme
    let bands: [MinimapModel.Band]
    let count: Int
    let visible: Range<Int>
    let onSeek: (Int) -> Void

    public init(bands: [MinimapModel.Band], count: Int, visible: Range<Int>, onSeek: @escaping (Int) -> Void) {
        self.bands = bands
        self.count = count
        self.visible = visible
        self.onSeek = onSeek
    }

    public var body: some View {
        let p = theme.palette
        GeometryReader { geo in
            Canvas { ctx, size in
                guard !bands.isEmpty else { return }
                let h = size.height / CGFloat(bands.count)
                for (i, b) in bands.enumerated() where b.weight > 0 {
                    let color: RGBA = b.tone == .added ? p.done : b.tone == .removed ? p.error : p.ink3
                    let rect = CGRect(x: Space.xs, y: CGFloat(i) * h, width: (size.width - Space.xs * 2) * b.weight, height: max(h - 0.5, 0.5))
                    ctx.fill(Path(rect), with: .color(color.with(alpha: b.tone == .plain ? 0.55 : 0.85).color))
                }
                guard count > 0, !visible.isEmpty else { return }
                let y = size.height * CGFloat(visible.lowerBound) / CGFloat(count)
                let vh = max(size.height * CGFloat(visible.count) / CGFloat(count), 4)
                let box = CGRect(x: 0, y: min(y, size.height - vh), width: size.width, height: vh)
                ctx.fill(Path(box), with: .color(p.accent.with(alpha: 0.16).color))
                ctx.stroke(Path(box), with: .color(p.accent.with(alpha: 0.5).color), lineWidth: Size.seam)
            }
            .contentShape(Rectangle())
            .gesture(
                DragGesture(minimumDistance: 0).onChanged { g in
                    onSeek(MinimapModel.line(atFraction: Double(g.location.y / max(geo.size.height, 1)), count: count))
                }
            )
        }
        .frame(width: Self.width)
        .accessibilityElement()
        .accessibilityLabel(L.s("code.minimap"))
    }
}
