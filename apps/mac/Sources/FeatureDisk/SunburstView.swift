import AppKit
import SwiftUI
import OrreryBridge
import OrreryUI

struct SunburstView: View {
    static let side: CGFloat = 440
    let model: DiskModel
    @State private var hover: String?

    var body: some View {
        let items = model.sunItems
        ViewThatFits(in: .horizontal) {
            HStack(alignment: .top, spacing: Space.xxl) {
                chart(items, side: Self.side)
                legend(items).frame(minWidth: Size.orbitCard)
            }
            VStack(alignment: .leading, spacing: Space.xl) {
                chart(items, side: Self.side * 0.75)
                legend(items)
            }
        }
    }

    private func chart(_ items: [SunItem], side: CGFloat) -> some View {
        VStack(alignment: .leading, spacing: Space.md) {
            SunburstCanvas(items: items, selected: model.selected, side: side, hover: $hover) { item, additive in
                Task { await model.sunPick(item.entry, additive: additive) }
            }
            .accessibilityRepresentation { table(items) }
            KitText(caption(items), .caption, tone: .tertiary, lines: 2).frame(width: side, alignment: .leading)
        }
    }

    private func caption(_ items: [SunItem]) -> String {
        guard let item = items.first(where: { $0.id == hover }) else { return L.s("disk.sun.hint") }
        return "\(item.entry.name) \(DiskFormat.size(item.entry.size))"
    }

    private func table(_ items: [SunItem]) -> some View {
        VStack {
            ForEach(items) { item in
                Button(SunburstView.rowLabel(item)) { Task { await model.sunPick(item.entry, additive: false) } }
                    .accessibilityAddTraits(model.selected.contains(item.entry.path) ? .isSelected : [])
                    .accessibilityAction(named: Text(L.s("disk.sun.select"))) { model.toggle(item.entry.path) }
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("disk.sun.table"))
    }

    static func rowLabel(_ item: SunItem) -> String {
        let size = "\(DiskFormat.size(item.entry.size)) \(DiskFormat.percentText(item.share, of: 1))"
        return L.f("disk.sun.row", item.entry.name, L.s(item.entry.dir ? "disk.sun.folder" : "disk.sun.file"), size, item.wedge.ring + 1)
    }

    private func legend(_ items: [SunItem]) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(items.filter { $0.wedge.ring == 0 }.prefix(Sunburst.legendMax)) { item in
                SunLegendRow(model: model, item: item)
            }
            KitText(L.f("disk.sun.rings", model.sunExpanded), .caption, tone: .tertiary, lines: 2).padding(.top, Space.sm)
        }
    }
}

struct SunLegendRow: View {
    let model: DiskModel
    let item: SunItem

    var body: some View {
        let entry = item.entry
        let on = model.selected.contains(entry.path)
        HStack(spacing: Space.sm) {
            Button { model.toggle(entry.path) } label: {
                KitIcon(on ? .checkOn : .checkOff, size: .lg, tone: on ? .accent : .tertiary)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(entry.name)
            .accessibilityAddTraits(on ? .isSelected : [])
            KitIcon(entry.dir ? .folder : .file, tone: DiskPresentation.tone(entry.group))
            Button { Task { await model.sunPick(entry, additive: false) } } label: {
                KitText(entry.name, .small).frame(maxWidth: .infinity, alignment: .leading)
            }
            .buttonStyle(.plain)
            .help(entry.path)
            KitText(DiskFormat.size(entry.size), .monoSmall, tone: .secondary)
        }
        .frame(height: Size.row)
        .padding(.horizontal, Space.md)
        .kitSurface(on ? .selected : .clear)
        .accessibilityElement(children: .contain)
    }
}

struct SunburstCanvas: View {
    @Environment(ThemeStore.self) private var theme
    let items: [SunItem]
    let selected: Set<String>
    let side: CGFloat
    @Binding var hover: String?
    let onPick: (SunItem, Bool) -> Void

    var body: some View {
        let p = theme.palette
        Canvas { ctx, size in
            let c = CGPoint(x: size.width / 2, y: size.height / 2)
            let radius = min(size.width, size.height) / 2
            for item in items {
                let path = Self.path(item.wedge, center: c, radius: radius)
                let on = selected.contains(item.entry.path)
                let tint = DiskPresentation.tone(item.entry.group).rgba(p)
                let alpha = on ? 0.75 : item.id == hover ? 0.56 : p.isDark ? 0.4 : 0.32
                ctx.fill(path, with: .color(tint.with(alpha: alpha).color))
                ctx.stroke(path, with: .color(on ? p.accent.color : tint.with(alpha: 0.7).color), lineWidth: on ? Size.focusRing : Size.seam)
            }
        }
        .frame(width: side, height: side)
        .contentShape(Circle())
        .onContinuousHover { phase in
            if case .active(let at) = phase { hover = item(at: at)?.id } else { hover = nil }
        }
        .gesture(SpatialTapGesture().onEnded { v in
            if let hit = item(at: v.location) { onPick(hit, NSEvent.modifierFlags.contains(.command)) }
        })
    }

    private func item(at point: CGPoint) -> SunItem? {
        let half = Double(side) / 2
        let index = Sunburst.hit(items.map(\.wedge), rings: Sunburst.rings, dx: (Double(point.x) - half) / half, dy: (Double(point.y) - half) / half)
        return index.map { items[$0] }
    }

    static func path(_ w: SunWedge, center: CGPoint, radius: CGFloat) -> Path {
        let bounds = Sunburst.ringBounds(w.ring, rings: Sunburst.rings)
        let inner = radius * bounds.lo + Size.seam / 2
        let outer = radius * bounds.hi - Size.seam / 2
        let start = Angle(radians: w.a0 - .pi / 2)
        let end = Angle(radians: w.a1 - .pi / 2)
        var path = Path()
        path.addArc(center: center, radius: outer, startAngle: start, endAngle: end, clockwise: false)
        path.addArc(center: center, radius: inner, startAngle: end, endAngle: start, clockwise: true)
        path.closeSubpath()
        return path
    }
}
