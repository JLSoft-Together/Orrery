import AppKit

struct CursorSet {
    private(set) var ranges: [NSRange] = []

    var isActive: Bool { ranges.count > 1 }

    mutating func set(_ r: [NSRange]) {
        ranges = r.sorted { $0.location < $1.location }
    }

    mutating func clear() { ranges = [] }

    mutating func add(_ r: NSRange) {
        ranges.append(r)
        ranges.sort { $0.location < $1.location }
    }
}

@MainActor
extension EditorView {
    func typeAtCursors(_ text: String) {
        applyAtCursors { _ in text }
    }

    func backspaceAtCursors() {
        applyAtCursors(deleteBack: true) { _ in "" }
    }

    private func applyAtCursors(deleteBack: Bool = false, _ replacement: (NSRange) -> String) {
        var targets = cursors.ranges
        if deleteBack {
            targets = targets.map { r in
                r.length > 0 ? r : (r.location > 0 ? NSRange(location: r.location - 1, length: 1) : r)
            }
        }
        let texts = targets.map(replacement)
        let ranges = targets.map { NSValue(range: $0) }
        guard textView.shouldChangeText(inRanges: ranges, replacementStrings: texts) else { return }
        textView.textStorage?.beginEditing()
        for (r, t) in zip(targets, texts).reversed() { textView.textStorage?.replaceCharacters(in: r, with: t) }
        textView.textStorage?.endEditing()
        var shift = 0
        var out: [NSRange] = []
        for (r, t) in zip(targets, texts) {
            let len = (t as NSString).length
            out.append(NSRange(location: r.location + shift + len, length: 0))
            shift += len - r.length
        }
        textView.didChangeText()
        cursors.set(out)
        if let first = out.first { textView.setSelectedRange(first) }
        caretOverlay.needsDisplay = true
    }
}

final class CaretOverlay: NSView {
    weak var editor: EditorView?

    override var isFlipped: Bool { true }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    override func draw(_ dirtyRect: NSRect) {
        guard let editor, editor.cursors.isActive, let tlm = editor.textView.textLayoutManager else { return }
        let cs = editor.contentStorage
        editor.theme.foreground.setFill()
        let origin = editor.textView.textContainerOrigin
        for r in editor.cursors.ranges {
            guard let loc = cs.location(cs.documentRange.location, offsetBy: r.location) else { continue }
            tlm.enumerateTextSegments(
                in: NSTextRange(location: loc), type: .standard, options: [.rangeNotRequired]
            ) { _, frame, _, _ in
                NSRect(x: frame.minX + origin.x, y: frame.minY + origin.y, width: 1.5, height: frame.height).fill()
                return false
            }
        }
    }
}
