import SwiftUI

public struct HeatCell: View {
    @Environment(ThemeStore.self) private var theme
    let level: Int
    let label: String?

    public init(level: Int, label: String? = nil) {
        self.level = min(max(level, 0), 4)
        self.label = label
    }

    public static func fill(level: Int, palette p: Palette) -> RGBA {
        guard level > 0 else { return p.line2 }
        let alpha = [0, 0.22, 0.42, 0.68, 1.0][min(level, 4)]
        return p.accent.with(alpha: alpha)
    }

    public var body: some View {
        RoundedRectangle(cornerRadius: Radius.tag / 3, style: .continuous)
            .fill(Self.fill(level: level, palette: theme.palette).color)
            .frame(width: Size.heatCell, height: Size.heatCell)
            .accessibilityElement()
            .accessibilityLabel(label ?? "")
            .accessibilityValue("\(level)")
    }
}

public struct SizeBar: View {
    let fraction: Double
    let tone: Tone

    public init(fraction: Double, tone: Tone = .accent) {
        self.fraction = fraction
        self.tone = tone
    }

    public var body: some View {
        Meter(fraction: fraction, tone: tone, width: Size.sizeBar)
    }
}

public struct TreemapCell: Identifiable, Sendable, Equatable {
    public var id: String
    public var x: Double
    public var y: Double
    public var w: Double
    public var h: Double
    public var title: String
    public var detail: String
    public var tone: Tone
    public var selected: Bool

    public init(id: String, x: Double, y: Double, w: Double, h: Double, title: String, detail: String, tone: Tone, selected: Bool) {
        self.id = id
        self.x = x
        self.y = y
        self.w = w
        self.h = h
        self.title = title
        self.detail = detail
        self.tone = tone
        self.selected = selected
    }

    public var rect: CGRect { CGRect(x: x, y: y, width: w, height: h) }
}

public struct TreemapCanvas: View {
    @Environment(ThemeStore.self) private var theme
    let cells: (CGSize) -> [TreemapCell]
    let onTap: (String) -> Void
    let onOpen: (String) -> Void

    public init(cells: @escaping (CGSize) -> [TreemapCell], onTap: @escaping (String) -> Void, onOpen: @escaping (String) -> Void) {
        self.cells = cells
        self.onTap = onTap
        self.onOpen = onOpen
    }

    public var body: some View {
        GeometryReader { geo in
            let items = cells(geo.size)
            let p = theme.palette
            Canvas { ctx, _ in
                for c in items {
                    let r = c.rect.insetBy(dx: Size.seam, dy: Size.seam)
                    guard r.width > 0, r.height > 0 else { continue }
                    let tint = c.tone.rgba(p)
                    let path = Path(roundedRect: r, cornerRadius: Radius.tag / 3, style: .continuous)
                    ctx.fill(path, with: .color(tint.with(alpha: p.isDark ? 0.34 : 0.26).color))
                    ctx.stroke(path, with: .color(c.selected ? p.accent.color : tint.with(alpha: 0.7).color), lineWidth: c.selected ? Size.focusRing : Size.seam)
                    if r.width > Size.sizeBar / 2, r.height > Size.row {
                        let title = Text(c.title).font(TypeStyle.smallStrong.font).foregroundColor(p.ink.color)
                        let detail = Text(c.detail).font(TypeStyle.caption.font).foregroundColor(p.ink2.color)
                        ctx.drawLayer { layer in
                            layer.clip(to: Path(r))
                            layer.draw(layer.resolve(title), at: CGPoint(x: r.minX + Space.md, y: r.minY + Space.sm), anchor: .topLeading)
                            layer.draw(layer.resolve(detail), at: CGPoint(x: r.minX + Space.md, y: r.minY + Space.sm + Size.row / 2 + Space.xxs), anchor: .topLeading)
                        }
                    }
                }
            }
            .contentShape(Rectangle())
            .gesture(
                SpatialTapGesture(count: 2).onEnded { v in
                    if let c = items.first(where: { $0.rect.contains(v.location) }) { onOpen(c.id) }
                }
                .exclusively(before: SpatialTapGesture().onEnded { v in
                    if let c = items.first(where: { $0.rect.contains(v.location) }) { onTap(c.id) }
                })
            )
        }
        .frame(minHeight: Size.treemap)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(L.s("disk.mode.map"))
    }
}
