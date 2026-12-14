import AppKit

final class GutterRuler: NSRulerView {
    weak var editor: EditorView?
    private let lineAttrs: [NSAttributedString.Key: Any]
    private let theme: EditorTheme

    init(scrollView: NSScrollView, theme: EditorTheme) {
        self.theme = theme
        lineAttrs = [
            .font: NSFont.monospacedDigitSystemFont(ofSize: 10, weight: .regular),
            .foregroundColor: theme.gutterText,
        ]
        super.init(scrollView: scrollView, orientation: .verticalRuler)
        ruleThickness = 52
    }

    required init(coder: NSCoder) { fatalError() }

    override var isFlipped: Bool { true }

    override func draw(_ dirtyRect: NSRect) {
        theme.gutterBackground.setFill()
        dirtyRect.fill()
        drawHashMarksAndLabels(in: dirtyRect)
    }

    override func drawHashMarksAndLabels(in rect: NSRect) {
        guard let editor else { return }
        let tv = editor.textView
        guard let tlm = tv.textLayoutManager,
            let cs = tlm.textContentManager as? NSTextContentStorage,
            let viewport = tlm.textViewportLayoutController.viewportRange
        else { return }
        let origin = tv.textContainerOrigin
        let visible = tv.visibleRect
        let markers = editor.markers
        var drawn = 0
        tlm.enumerateTextLayoutFragments(from: viewport.location, options: [.ensuresLayout]) { frag in
            let y = frag.layoutFragmentFrame.minY + origin.y
            if y > visible.maxY { return false }
            let offset = cs.offset(from: cs.documentRange.location, to: frag.rangeInElement.location)
            let line = editor.engine.line(forOffset: offset)
            let local = self.convert(NSPoint(x: 0, y: y), from: tv)
            let h = frag.layoutFragmentFrame.height
            let label = String(line + 1) as NSString
            let size = label.size(withAttributes: self.lineAttrs)
            label.draw(
                at: NSPoint(x: self.ruleThickness - size.width - 10, y: local.y + (h - size.height) / 2),
                withAttributes: self.lineAttrs)
            if let m = markers.diff[line] {
                switch m {
                case .added: NSColor.systemGreen.setFill()
                case .modified: NSColor.systemOrange.setFill()
                case .deleted: NSColor.systemRed.setFill()
                }
                NSRect(x: 0, y: local.y, width: 3, height: h).fill()
            }
            if markers.bookmarks.contains(line) {
                NSColor.systemBlue.setFill()
                NSBezierPath(ovalIn: NSRect(x: 6, y: local.y + h / 2 - 3, width: 6, height: 6)).fill()
            }
            drawn += 1
            return true
        }
        editor.lastGutterLines = drawn
    }

    override func mouseDown(with event: NSEvent) {
        guard let editor else { return }
        let tv = editor.textView
        let p = convert(event.locationInWindow, from: nil)
        let tvPoint = tv.convert(p, from: self)
        if let line = editor.line(atTextViewPoint: tvPoint) {
            editor.toggleBookmark(line: line)
        }
    }
}
