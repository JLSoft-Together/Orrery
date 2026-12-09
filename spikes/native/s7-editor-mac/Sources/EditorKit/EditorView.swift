import AppKit
import os

private let signposter = OSSignposter(subsystem: "dev.ccm.spike.s7", category: "editor")

@MainActor
final class EditorView: NSObject, NSTextStorageDelegate {
    let scrollView: NSScrollView
    let textView: EditorTextView
    let contentStorage: NSTextContentStorage
    let layoutManager: NSTextLayoutManager
    private(set) var engine: EditorEngine
    private(set) var markers = LineMarkers()
    var lastGutterLines = 0
    var cursors = CursorSet()
    let caretOverlay = CaretOverlay()
    var theme: EditorTheme
    private var gutter: GutterRuler!
    private var pendingEffect: EditEffect?
    private var version = 0
    private var highlightedLines: Range<Int> = 0..<0
    private let worker = DispatchQueue(label: "s7.highlight", qos: .userInitiated)
    var onHighlightApplied: (() -> Void)?
    private var scrollObserver: NSObjectProtocol?
    private var frameObserver: NSObjectProtocol?
    let wrapper = FlippedDocumentView()
    private(set) var contentWidth: CGFloat = 0
    private var scrollRefreshScheduled = false

    init(frame: NSRect, theme: EditorTheme = .dark) {
        self.theme = theme
        engine = EditorEngine(text: "")
        contentStorage = NSTextContentStorage()
        layoutManager = NSTextLayoutManager()
        contentStorage.addTextLayoutManager(layoutManager)
        let container = NSTextContainer(size: NSSize(width: 4000, height: CGFloat.greatestFiniteMagnitude))
        container.widthTracksTextView = false
        layoutManager.textContainer = container
        textView = EditorTextView(frame: frame, textContainer: container)
        scrollView = NSScrollView(frame: frame)
        super.init()
        configure()
    }

    private func configure() {
        textView.isRichText = false
        textView.allowsUndo = true
        textView.isHorizontallyResizable = false
        textView.isVerticallyResizable = true
        textView.autoresizingMask = []
        textView.minSize = NSSize(width: 0, height: 0)
        textView.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        textView.postsFrameChangedNotifications = true
        textView.font = theme.font
        textView.textColor = theme.foreground
        textView.backgroundColor = theme.background
        textView.insertionPointColor = theme.foreground
        textView.isAutomaticQuoteSubstitutionEnabled = false
        textView.isAutomaticDashSubstitutionEnabled = false
        textView.isAutomaticTextReplacementEnabled = false
        textView.isAutomaticSpellingCorrectionEnabled = false
        textView.isContinuousSpellCheckingEnabled = false
        textView.isGrammarCheckingEnabled = false
        textView.usesFindBar = false
        textView.textContainerInset = NSSize(width: 4, height: 4)
        textView.typingAttributes = [.font: theme.font, .foregroundColor: theme.foreground]
        textView.editor = self
        textView.onDidChange = { [weak self] in self?.didChangeText() }
        contentStorage.textStorage?.delegate = self
        wrapper.addSubview(textView)
        scrollView.documentView = wrapper
        frameObserver = NotificationCenter.default.addObserver(
            forName: NSView.frameDidChangeNotification, object: textView, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.syncWrapper() }
        }
        caretOverlay.editor = self
        caretOverlay.frame = textView.bounds
        caretOverlay.autoresizingMask = [.width, .height]
        textView.addSubview(caretOverlay)
        scrollView.hasVerticalScroller = true
        scrollView.hasHorizontalScroller = true
        scrollView.drawsBackground = true
        scrollView.backgroundColor = theme.background
        gutter = GutterRuler(scrollView: scrollView, theme: theme)
        gutter.editor = self
        scrollView.verticalRulerView = gutter
        scrollView.hasVerticalRuler = true
        scrollView.rulersVisible = true
        gutter.clientView = textView
        scrollView.contentView.postsBoundsChangedNotifications = true
        scrollObserver = NotificationCenter.default.addObserver(
            forName: NSView.boundsDidChangeNotification, object: scrollView.contentView, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.viewportMoved() }
        }
    }

    func load(text: String) {
        let state = signposter.beginInterval("load")
        version += 1
        engine = EditorEngine(text: text)
        markers = LineMarkers()
        pendingEffect = nil
        highlightedLines = 0..<0
        textView.undoManager?.removeAllActions()
        contentStorage.textStorage?.delegate = nil
        textView.string = text
        contentStorage.textStorage?.delegate = self
        textView.font = theme.font
        textView.textColor = theme.foreground
        contentWidth = 0
        updateContentWidth(force: true)
        signposter.endInterval("load", state)
    }

    private var charWidth: CGFloat { theme.font.maximumAdvancement.width }

    private func syncWrapper() {
        let h = textView.frame.height
        if wrapper.frame.height != h || wrapper.frame.width != textView.frame.width {
            wrapper.setFrameSize(NSSize(width: textView.frame.width, height: h))
        }
    }

    func updateContentWidth(force: Bool = false) {
        let need = ceil(CGFloat(engine.maxLineLength() + 300) * charWidth) + 48
        let target = min(max(need, 3_000), 20_000)
        if abs(target - contentWidth) < 1 { return }
        contentWidth = target
        textView.minSize = NSSize(width: target, height: 0)
        textView.maxSize = NSSize(width: target, height: CGFloat.greatestFiniteMagnitude)
        textView.setFrameSize(NSSize(width: target, height: textView.frame.height))
        textView.textContainer?.size = NSSize(width: target, height: CGFloat.greatestFiniteMagnitude)
        syncWrapper()
    }

    func startBackgroundStatePass() {
        let e = engine
        worker.async { e.fullStatePass() }
    }

    nonisolated func textStorage(
        _ textStorage: NSTextStorage, didProcessEditing editedMask: NSTextStorageEditActions,
        range editedRange: NSRange, changeInLength delta: Int
    ) {
        guard editedMask.contains(.editedCharacters) else { return }
        let newText = (textStorage.string as NSString).substring(with: editedRange)
        MainActor.assumeIsolated {
            let oldLength = editedRange.length - delta
            let effect = engine.applyEdit(
                range: NSRange(location: editedRange.location, length: oldLength),
                replacement: Array(newText.utf16))
            markers.applyEdit(
                firstLine: effect.firstLine, removedLines: effect.removedLines, insertedLines: effect.insertedLines)
            if markers.diff[effect.firstLine] == nil { markers.setDiff(effect.firstLine, .modified) }
            if effect.insertedLines > 1 {
                for l in effect.firstLine..<(effect.firstLine + effect.insertedLines)
                where markers.diff[l] == nil { markers.setDiff(l, .added) }
            }
            if let p = pendingEffect {
                let first = min(p.firstLine, effect.firstLine)
                pendingEffect = EditEffect(
                    firstLine: first, removedLines: 1, insertedLines: 1, stateChanged: p.stateChanged || effect.stateChanged)
            } else {
                pendingEffect = effect
            }
        }
    }

    private func didChangeText() {
        let s = signposter.beginInterval("edit.highlight")
        version += 1
        if let eff = pendingEffect {
            highlightVisible(sync: true)
            if eff.stateChanged { highlightVisible(sync: false) }
        }
        pendingEffect = nil
        gutter.needsDisplay = true
        signposter.endInterval("edit.highlight", s)
    }

    private func viewportMoved() {
        gutter.needsDisplay = true
        if scrollRefreshScheduled { return }
        scrollRefreshScheduled = true
        DispatchQueue.main.async { [weak self] in
            guard let self else { return }
            self.scrollRefreshScheduled = false
            self.highlightVisible(sync: false)
        }
    }

    func visibleLineRange(margin: Int = 20) -> Range<Int> {
        guard let vr = layoutManager.textViewportLayoutController.viewportRange else { return 0..<0 }
        let a = contentStorage.offset(from: contentStorage.documentRange.location, to: vr.location)
        let b = contentStorage.offset(from: contentStorage.documentRange.location, to: vr.endLocation)
        let la = max(0, engine.line(forOffset: a) - margin)
        let lb = min(engine.lineCount, engine.line(forOffset: b) + 1 + margin)
        return la..<max(la, lb)
    }

    func highlightVisible(sync: Bool) {
        let lines = visibleLineRange()
        if lines.isEmpty { return }
        let v = version
        let e = engine
        if sync {
            apply(spans: e.spans(lines: lines), lines: lines)
            return
        }
        worker.async { [weak self] in
            let result = e.spans(lines: lines)
            DispatchQueue.main.async {
                MainActor.assumeIsolated {
                    guard let self, self.version == v, self.engine === e else { return }
                    self.apply(spans: result, lines: lines)
                    self.onHighlightApplied?()
                }
            }
        }
    }

    private func range(_ r: NSRange) -> NSTextRange? {
        let doc = contentStorage.documentRange
        guard let s = contentStorage.location(doc.location, offsetBy: r.location),
            let e = contentStorage.location(s, offsetBy: r.length)
        else { return nil }
        return NSTextRange(location: s, end: e)
    }

    private func apply(spans: [LineSpans], lines: Range<Int>) {
        let s = signposter.beginInterval("apply")
        guard let first = spans.first, let last = spans.last else { return }
        let begin = first.start
        let endLine = last.line + 1
        let end = endLine < engine.lineCount ? engine.lineStart(endLine) : engine.length
        if let whole = range(NSRange(location: begin, length: end - begin)) {
            layoutManager.removeRenderingAttribute(.foregroundColor, for: whole)
        }
        for ls in spans {
            for sp in ls.spans {
                guard let color = theme.palette[sp.kind],
                    let r = range(NSRange(location: ls.start + Int(sp.location), length: Int(sp.length)))
                else { continue }
                layoutManager.addRenderingAttribute(.foregroundColor, value: color, for: r)
            }
        }
        highlightedLines = lines
        signposter.endInterval("apply", s)
    }

    func line(atTextViewPoint p: NSPoint) -> Int? {
        let origin = textView.textContainerOrigin
        let pt = CGPoint(x: 0, y: p.y - origin.y)
        guard let frag = layoutManager.textLayoutFragment(for: pt) else { return nil }
        let off = contentStorage.offset(from: contentStorage.documentRange.location, to: frag.rangeInElement.location)
        return engine.line(forOffset: off)
    }

    func toggleBookmark(line: Int) {
        markers.toggleBookmark(line)
        gutter.needsDisplay = true
    }

    func setDiffMark(line: Int, _ mark: DiffMark?) {
        markers.setDiff(line, mark)
        gutter.needsDisplay = true
    }

    func scrollTo(line: Int) {
        let off = engine.lineStart(line)
        guard let loc = contentStorage.location(contentStorage.documentRange.location, offsetBy: off) else { return }
        var y: CGFloat?
        layoutManager.enumerateTextLayoutFragments(from: loc, options: [.ensuresLayout]) { f in
            y = f.layoutFragmentFrame.minY
            return false
        }
        guard let y else { return }
        let clip = scrollView.contentView
        clip.scroll(to: NSPoint(x: clip.bounds.origin.x, y: max(0, y + textView.textContainerOrigin.y - 40)))
        scrollView.reflectScrolledClipView(clip)
    }

    func replaceAll(pattern: String, template: String, options: NSRegularExpression.Options = []) throws -> Int {
        let re = try NSRegularExpression(pattern: pattern, options: options)
        let text = textView.string
        let full = NSRange(location: 0, length: (text as NSString).length)
        let ms = re.matches(in: text, range: full)
        if ms.isEmpty { return 0 }
        let ranges = ms.map { NSValue(range: $0.range) }
        let repl = ms.map { re.replacementString(for: $0, in: text, offset: 0, template: template) }
        guard textView.shouldChangeText(inRanges: ranges, replacementStrings: repl) else { return 0 }
        textView.textStorage?.beginEditing()
        for (m, r) in zip(ms, repl).reversed() { textView.textStorage?.replaceCharacters(in: m.range, with: r) }
        textView.textStorage?.endEditing()
        textView.didChangeText()
        return ms.count
    }

    func findAll(pattern: String, options: NSRegularExpression.Options = []) throws -> [NSRange] {
        try engine.matches(pattern: pattern, options: options)
    }
}

final class FlippedDocumentView: NSView {
    override var isFlipped: Bool { true }
}
