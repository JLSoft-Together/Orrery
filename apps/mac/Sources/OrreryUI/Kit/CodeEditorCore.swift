import AppKit
import OrreryBridge

struct EditorSnapshot: Equatable {
    var lineCount: Int
    var visible: Range<Int>
    var caretLine: Int
    var limited: Bool
}

@MainActor
final class EditorCore: NSObject, NSTextViewDelegate, NSTextStorageDelegate {
    let scroll = NSScrollView()
    let textView: EditorTextView
    private let storage = NSTextStorage()
    let layout = NSLayoutManager()
    let container = NSTextContainer(size: NSSize(width: 1e7, height: 1e7))

    private(set) var index = LineIndex("")
    private(set) var limited = false
    private var highlighter: IncrementalHighlighter?
    private var palette: Palette?
    private var covered = NSRange(location: 0, length: 0)
    private var suppress = false
    private var colored = false
    private(set) var wraps = false
    private(set) var path: String?
    lazy var gutter = EditorGutterView(core: self)

    var onState: (EditorSnapshot) -> Void = { _ in }
    var onChanged: () -> Void = {}

    override init() {
        layout.allowsNonContiguousLayout = true
        storage.addLayoutManager(layout)
        layout.addTextContainer(container)
        container.widthTracksTextView = false
        container.lineFragmentPadding = Space.md
        textView = EditorTextView(frame: .zero, textContainer: container)
        super.init()
        textView.configureHistory()
        textView.isRichText = false
        textView.allowsUndo = true
        textView.drawsBackground = false
        textView.isEditable = true
        textView.isSelectable = true
        textView.isHorizontallyResizable = true
        textView.isVerticallyResizable = true
        textView.autoresizingMask = []
        textView.maxSize = NSSize(width: 1e7, height: 1e7)
        textView.textContainerInset = NSSize(width: 0, height: Space.sm)
        textView.isAutomaticQuoteSubstitutionEnabled = false
        textView.isAutomaticDashSubstitutionEnabled = false
        textView.isAutomaticTextReplacementEnabled = false
        textView.isAutomaticSpellingCorrectionEnabled = false
        textView.isContinuousSpellCheckingEnabled = false
        textView.smartInsertDeleteEnabled = false
        textView.delegate = self
        textView.onHistory = { [weak self] in self?.afterEdit() }
        storage.delegate = self
        scroll.documentView = textView
        scroll.drawsBackground = false
        scroll.hasVerticalScroller = true
        scroll.hasHorizontalScroller = true
        scroll.autohidesScrollers = true
        scroll.borderType = .noBorder
        scroll.contentView.postsBoundsChangedNotifications = true
        NotificationCenter.default.addObserver(self, selector: #selector(scrolled), name: NSView.boundsDidChangeNotification, object: scroll.contentView)
        textView.setAccessibilityLabel(L.s("code.editor"))
    }

    func apply(palette p: Palette) {
        guard palette != p else { return }
        palette = p
        textView.font = TypeStyle.mono.nsFont
        textView.textColor = p.ink.nsColor
        textView.insertionPointColor = p.accent.nsColor
        textView.selectedTextAttributes = [.backgroundColor: p.accent.with(alpha: 0.28).nsColor]
        covered = NSRange(location: 0, length: 0)
        gutter.palette = p
        refresh()
    }

    func markWrap(_ on: Bool) { wraps = on }

    func replaceAll(_ text: String) {
        let all = NSRange(location: 0, length: (textView.string as NSString).length)
        guard textView.shouldChangeText(in: all, replacementString: text) else { return }
        textView.textStorage?.replaceCharacters(in: all, with: NSAttributedString(string: text, attributes: textView.typingAttributes))
        textView.didChangeText()
    }

    func setText(_ text: String, path: String?) {
        self.path = path
        suppress = true
        textView.string = text
        suppress = false
        textView.setSelectedRange(NSRange(location: 0, length: 0))
        textView.resetHistory()
        highlighter = nil
        limited = !SyntaxBridge.withinLimit(text)
        if !limited, let path, let lang = SyntaxBridge.languageName(path: path) {
            let h = IncrementalHighlighter(lang: lang)
            if h.isSupported {
                h.setText(text)
                highlighter = h
            }
        }
        covered = NSRange(location: 0, length: 0)
        index = LineIndex(nsText)
        scroll.contentView.scroll(to: .zero)
        scroll.reflectScrolledClipView(scroll.contentView)
        afterEdit()
    }

    var nsText: NSString { storage.mutableString }

    nonisolated func textStorage(_ ts: NSTextStorage, didProcessEditing mask: NSTextStorageEditActions, range: NSRange, changeInLength delta: Int) {
        MainActor.assumeIsolated {
            guard !suppress, mask.contains(.editedCharacters) else { return }
            let old = NSRange(location: range.location, length: range.length - delta)
            let rep = nsText.substring(with: range) as NSString
            index.apply(old: old, replacement: rep)
            guard let h = highlighter else { return }
            if !h.edit(old, replacement: rep as String) { h.setText(storage.string) }
            covered = NSRange(location: 0, length: 0)
        }
    }

    func textDidChange(_ notification: Notification) {
        afterEdit()
        onChanged()
    }

    func textViewDidChangeSelection(_ notification: Notification) {
        textView.grouper.selectionChanged(textView.selectedRange())
        publish()
    }

    @objc private func scrolled() {
        refresh()
        publish()
    }

    func afterEdit() {
        refresh()
        publish()
    }

    func visibleChars() -> NSRange {
        guard nsText.length > 0 else { return NSRange(location: 0, length: 0) }
        let origin = textView.textContainerOrigin
        let rect = scroll.contentView.bounds.offsetBy(dx: -origin.x, dy: -origin.y)
        let glyphs = layout.glyphRange(forBoundingRect: rect, in: container)
        return layout.characterRange(forGlyphRange: glyphs, actualGlyphRange: nil)
    }

    func refresh() {
        guard let p = palette else { return }
        guard let h = highlighter, !limited else {
            if colored {
                layout.removeTemporaryAttribute(.foregroundColor, forCharacterRange: NSRange(location: 0, length: nsText.length))
                colored = false
            }
            return
        }
        let vis = visibleChars()
        if covered.length > 0, HighlightWindow.covers(covered, vis) { return }
        colored = true
        let win = HighlightWindow.range(visible: vis, in: nsText)
        layout.removeTemporaryAttribute(.foregroundColor, forCharacterRange: win)
        let total = nsText.length
        for s in h.highlight(win) where s.start < s.end && s.end <= total {
            layout.addTemporaryAttribute(.foregroundColor, value: CodeSyntax.color(s.scope, p.syntax).nsColor, forCharacterRange: NSRange(location: s.start, length: s.end - s.start))
        }
        covered = win
    }

    func snapshot() -> EditorSnapshot {
        EditorSnapshot(
            lineCount: index.count,
            visible: visibleLines(),
            caretLine: index.line(at: textView.selectedRange().location),
            limited: limited
        )
    }

    private func publish() {
        gutter.needsDisplay = true
        onState(snapshot())
    }

    func seek(line: Int) {
        let target = index.offset(ofLine: line)
        let y: CGFloat
        if nsText.length == 0 {
            y = 0
        } else if target >= nsText.length {
            y = layout.extraLineFragmentRect.isEmpty ? layout.usedRect(for: container).maxY : layout.extraLineFragmentRect.minY
        } else {
            let g = layout.glyphIndexForCharacter(at: target)
            y = layout.lineFragmentRect(forGlyphAt: g, effectiveRange: nil).minY
        }
        let clip = scroll.contentView
        let want = NSRect(origin: NSPoint(x: clip.bounds.minX, y: y + textView.textContainerOrigin.y), size: clip.bounds.size)
        clip.scroll(to: clip.constrainBoundsRect(want).origin)
        scroll.reflectScrolledClipView(clip)
    }
}
