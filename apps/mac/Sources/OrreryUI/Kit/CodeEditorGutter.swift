import AppKit
import OrreryBridge

final class EditorGutterView: NSView {
    private weak var core: EditorCore?
    var palette: Palette? { didSet { needsDisplay = true } }

    init(core: EditorCore) {
        self.core = core
        super.init(frame: .zero)
        clipsToBounds = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override var isFlipped: Bool { true }

    static func width(lines: Int) -> CGFloat {
        let digits = max(String(max(lines, 1)).count, 3)
        let glyph = ("0" as NSString).size(withAttributes: [.font: TypeStyle.monoSmall.nsFont]).width
        return ceil(CGFloat(digits) * glyph) + Space.md * 2
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let core, let palette else { return }
        let caret = core.snapshot().caretLine
        for row in core.lineRows() {
            let attrs: [NSAttributedString.Key: Any] = [
                .font: TypeStyle.monoSmall.nsFont,
                .foregroundColor: (row.line == caret ? palette.ink : palette.ink3).nsColor,
            ]
            let text = String(row.line + 1) as NSString
            let size = text.size(withAttributes: attrs)
            text.draw(at: NSPoint(x: bounds.width - size.width - Space.md, y: row.y + (row.height - size.height) / 2), withAttributes: attrs)
        }
    }
}

struct EditorLineRow: Equatable {
    var line: Int
    var y: CGFloat
    var height: CGFloat
}

extension EditorCore {
    func visibleLines() -> Range<Int> {
        let shown = visibleChars()
        let lines = index.lines(in: shown)
        guard NSMaxRange(shown) >= nsText.length, lines.upperBound < index.count else { return lines }
        return lines.lowerBound..<index.count
    }

    func lineRows() -> [EditorLineRow] {
        let shift = textView.textContainerOrigin.y - scroll.contentView.bounds.minY
        return visibleLines().compactMap { line in
            let start = index.offset(ofLine: line)
            let rect: NSRect
            if start >= nsText.length {
                rect = layout.extraLineFragmentRect
            } else {
                rect = layout.lineFragmentRect(forGlyphAt: layout.glyphIndexForCharacter(at: start), effectiveRange: nil)
            }
            guard rect.height > 0 else { return nil }
            return EditorLineRow(line: line, y: rect.minY + shift, height: rect.height)
        }
    }

    func setWrap(_ on: Bool) {
        guard on != wraps else { return }
        markWrap(on)
        let width = on ? scroll.contentSize.width : 1e7
        textView.isHorizontallyResizable = !on
        textView.autoresizingMask = on ? [.width] : []
        scroll.hasHorizontalScroller = !on
        container.size = NSSize(width: width, height: 1e7)
        container.widthTracksTextView = on
        if on { textView.setFrameSize(NSSize(width: width, height: textView.frame.height)) }
        afterEdit()
    }

    func reload(_ text: String) {
        let caret = textView.selectedRange().location
        let line = index.line(at: caret)
        let column = caret - index.offset(ofLine: line)
        let origin = scroll.contentView.bounds.origin
        setText(text, path: path)
        let row = min(line, index.count - 1)
        let start = index.offset(ofLine: row)
        let end = row + 1 < index.count ? index.offset(ofLine: row + 1) - 1 : nsText.length
        var target = min(start + column, max(end, start))
        if target < nsText.length { target = nsText.rangeOfComposedCharacterSequence(at: target).location }
        textView.setSelectedRange(NSRange(location: target, length: 0))
        let clip = scroll.contentView
        let want = NSRect(origin: origin, size: clip.bounds.size)
        layout.ensureLayout(forBoundingRect: want, in: container)
        textView.sizeToFit()
        clip.scroll(to: clip.constrainBoundsRect(want).origin)
        scroll.reflectScrolledClipView(clip)
        afterEdit()
    }

    func ranges(of query: String, max limit: Int) -> [NSRange] {
        guard !query.isEmpty else { return [] }
        var out: [NSRange] = []
        var from = 0
        while from < nsText.length, out.count < limit {
            let hit = nsText.range(of: query, options: [.caseInsensitive], range: NSRange(location: from, length: nsText.length - from))
            guard hit.location != NSNotFound, hit.length > 0 else { break }
            out.append(hit)
            from = NSMaxRange(hit)
        }
        return out
    }

    func reveal(_ range: NSRange) {
        guard NSMaxRange(range) <= nsText.length else { return }
        textView.setSelectedRange(range)
        textView.scrollRangeToVisible(range)
        if textView.window != nil { textView.showFindIndicator(for: range) }
    }
}
