import AppKit
import OrreryBridge
import OrreryUI

struct TermGeometry: Equatable {
    var cellW: CGFloat
    var cellH: CGFloat
    var topAbs: Int
    var rows: Int
    var cols: Int

    func rect(abs: Int, colStart: Int, colEnd: Int) -> CGRect? {
        let r = abs - topAbs
        guard r >= 0, r < rows else { return nil }
        return CGRect(x: CGFloat(colStart) * cellW, y: CGFloat(r) * cellH, width: CGFloat(max(colEnd - colStart, 1)) * cellW, height: cellH)
    }

    func row(atY y: CGFloat) -> Int? {
        guard cellH > 0 else { return nil }
        let r = Int((y / cellH).rounded(.down))
        return r >= 0 && r < rows ? r : nil
    }

    func col(atX x: CGFloat) -> Int? {
        guard cellW > 0 else { return nil }
        let c = Int((x / cellW).rounded(.down))
        return c >= 0 && c < cols ? c : nil
    }
}

struct TermGutterMark: Equatable {
    enum Kind: Equatable { case ok, failed, bookmark }
    let abs: Int
    let kind: Kind
    var hash: UInt64 = 0
}

enum TermGutter {
    static func marks(_ m: ShellMarks) -> [TermGutterMark] {
        var out = m.commands.filter { $0.line >= 0 }.map { TermGutterMark(abs: $0.line, kind: $0.exitCode == 0 ? .ok : .failed, hash: $0.hash) }
        out += m.bookmarks.filter { $0.line >= 0 }.map { TermGutterMark(abs: $0.line, kind: .bookmark, hash: $0.hash) }
        return out
    }
}

@MainActor
final class TermOverlayView: NSView {
    weak var term: HubTerminalView?
    var hover: [TermLinkSpan] = [] {
        didSet { if hover != oldValue { needsDisplay = true } }
    }
    var gutter: [TermGutterMark] = [] {
        didSet {
            guard gutter != oldValue else { return }
            gutterRevision &+= 1
            needsDisplay = true
        }
    }
    private var gutterRevision = 0
    private var anchorCache = TermAnchorCache()

    private func placements(_ g: TermGeometry) -> [TermPlacement?] {
        let key = TermAnchorKey(revision: gutterRevision, topAbs: g.topAbs, rows: g.rows, liveTop: term?.anchorLiveTop() ?? 0)
        let marks = gutter
        let reach = TermAnchor.radius
        return anchorCache.resolve(key) {
            let rows = marks.contains { $0.hash != 0 } ? term?.anchorRows(max(g.topAbs - reach, 0)..<(g.topAbs + g.rows + reach)) ?? [:] : [:]
            return marks.map { mark in
                guard mark.abs >= g.topAbs - reach, mark.abs < g.topAbs + g.rows + reach else { return nil }
                let placed = TermAnchor.place(mark, rows: rows)
                return TermPlacement(abs: placed.abs, drifted: placed.drifted)
            }
        }
    }
    var colors = Colors()

    struct Colors {
        var ok = NSColor.systemGreen
        var failed = NSColor.systemRed
        var bookmark = NSColor.systemYellow
        var link = NSColor.labelColor
    }

    override var isFlipped: Bool { true }

    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    var hasContent: Bool { !hover.isEmpty || !gutter.isEmpty }

    func refresh() {
        if hasContent { needsDisplay = true }
    }

    override func draw(_ dirtyRect: NSRect) {
        guard hasContent, let g = term?.geometry() else { return }
        let barW: CGFloat = 3
        let placements = placements(g)
        for (i, mark) in gutter.enumerated() {
            guard i < placements.count, let placed = placements[i] else { continue }
            guard let r = g.rect(abs: placed.abs, colStart: 0, colEnd: 1) else { continue }
            let base: NSColor
            switch mark.kind {
            case .ok: base = colors.ok.withAlphaComponent(0.8)
            case .failed: base = colors.failed
            case .bookmark: base = colors.bookmark
            }
            (placed.drifted ? base.withAlphaComponent(0.25) : base).setFill()
            let x = mark.kind == .bookmark ? bounds.maxX - barW : 0
            CGRect(x: x, y: r.minY + 1, width: barW, height: max(r.height - 2, 1)).fill()
        }
        colors.link.setFill()
        for span in hover {
            guard let r = g.rect(abs: span.abs, colStart: span.colStart, colEnd: span.colEnd) else { continue }
            CGRect(x: r.minX, y: r.maxY - 2, width: r.width, height: 1).fill()
        }
    }
}
