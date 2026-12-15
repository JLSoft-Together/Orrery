import Foundation
import OrreryBridge
import OrreryUI

enum DiskPresentation {
    static func tone(_ g: DiskGroup) -> Tone {
        switch g {
        case .dir: .accent
        case .media: .agentCodex
        case .code: .status(.done)
        case .archive: .status(.waiting)
        case .doc: .secondary
        case .app: .agentClaude
        case .other: .tertiary
        }
    }

    static func cells(_ items: [DiskEntry], selected: Set<String>, size: CGSize) -> [TreemapCell] {
        let tiles = Treemap.layout(items.map(\.size), width: Double(size.width), height: Double(size.height))
        let total = items.reduce(0) { $0 + $1.size }
        return tiles.map { t in
            let e = items[t.index]
            return TreemapCell(
                id: e.path, x: t.x, y: t.y, w: t.w, h: t.h, title: e.name,
                detail: "\(DiskFormat.size(e.size)) \(DiskFormat.percentText(e.size, of: total))",
                tone: tone(e.group), selected: selected.contains(e.path)
            )
        }
    }

    static func usedTone(_ v: DiskVolume) -> Tone {
        v.usedPct >= 90 ? .status(.error) : .accent
    }
}
