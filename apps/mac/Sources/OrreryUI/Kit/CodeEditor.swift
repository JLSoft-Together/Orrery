import SwiftUI
import AppKit

@MainActor @Observable
public final class CodeEditorModel {
    public private(set) var lineCount = 1
    public private(set) var visible: Range<Int> = 0..<0
    public private(set) var caretLine = 0
    public private(set) var isLimited = false
    public private(set) var bands: [MinimapModel.Band] = []

    @ObservationIgnored let core = EditorCore()
    @ObservationIgnored public var onChange: () -> Void = {}
    @ObservationIgnored public var onSave: () -> Void = {}
    @ObservationIgnored public var onBlur: () -> Void = {}
    @ObservationIgnored public var onWindowResign: () -> Void = {}
    @ObservationIgnored private var bandTask: Task<Void, Never>?

    public init() {
        core.onState = { [weak self] s in self?.apply(s) }
        core.onChanged = { [weak self] in
            self?.rebuildBands()
            self?.onChange()
        }
        core.textView.onSave = { [weak self] in
            guard let self else { return false }
            self.onSave()
            return true
        }
        core.textView.onBlur = { [weak self] in self?.onBlur() }
        core.textView.onWindowResign = { [weak self] in self?.onWindowResign() }
    }

    public var onGoto: ((Bool) -> Void)? {
        get { core.textView.onGoto }
        set { core.textView.onGoto = newValue }
    }

    public var text: String { core.textView.string }
    public var caret: Int { core.textView.selectedRange().location }
    public var showsMinimap: Bool { !bands.isEmpty && visible.count < lineCount }

    public func setText(_ text: String, path: String? = nil) {
        core.setText(text, path: path)
        rebuildBands()
    }

    public func setCaret(_ offset: Int) {
        let n = (core.textView.string as NSString).length
        core.textView.setSelectedRange(NSRange(location: min(max(offset, 0), n), length: 0))
    }

    public func seek(line: Int) { core.seek(line: line) }

    public var isComposing: Bool { core.textView.hasMarkedText() }

    public func focus() { core.textView.requestFocus() }

    public func reload(_ text: String) {
        core.reload(text)
        rebuildBands()
    }

    public func replaceAll(_ text: String) { core.replaceAll(text) }

    public func ranges(of query: String, max: Int) -> [NSRange] { core.ranges(of: query, max: max) }

    public func reveal(_ range: NSRange) { core.reveal(range) }

    private func apply(_ s: EditorSnapshot) {
        if lineCount != s.lineCount { lineCount = s.lineCount }
        if visible != s.visible { visible = s.visible }
        if caretLine != s.caretLine { caretLine = s.caretLine }
        if isLimited != s.limited { isLimited = s.limited }
    }

    static let inlineBands = 2000

    nonisolated static func bands(starts: [Int], length: Int) -> [MinimapModel.Band] {
        let rows = starts.indices.map { i -> MinimapRow in
            let end = i + 1 < starts.count ? starts[i + 1] - 1 : length
            return MinimapRow(length: max(end - starts[i], 0))
        }
        return MinimapModel.bands(rows)
    }

    private func rebuildBands() {
        bandTask?.cancel()
        let starts = core.index.starts
        let length = core.index.length
        if starts.count <= Self.inlineBands {
            bands = Self.bands(starts: starts, length: length)
            return
        }
        bandTask = Task { [weak self] in
            let out = await Task.detached(priority: .utility) { Self.bands(starts: starts, length: length) }.value
            guard !Task.isCancelled else { return }
            self?.bands = out
        }
    }
}

public struct CodeEditor: View {
    @Environment(\.codeMinimap) private var allowsMinimap
    @Environment(ThemeStore.self) private var theme
    let model: CodeEditorModel
    let wrap: Bool
    let lineNumbers: Bool

    public init(_ model: CodeEditorModel, wrap: Bool = false, lineNumbers: Bool = false) {
        self.model = model
        self.wrap = wrap
        self.lineNumbers = lineNumbers
    }

    public var body: some View {
        VStack(spacing: 0) {
            if model.isLimited { CodePlainNotice() }
            HStack(spacing: 0) {
                if lineNumbers {
                    GutterRepresentable(core: model.core)
                        .frame(width: EditorGutterView.width(lines: model.lineCount))
                        .accessibilityHidden(true)
                }
                EditorRepresentable(core: model.core, palette: theme.palette, wrap: wrap)
                if model.showsMinimap {
                    Minimap(bands: model.bands, count: model.lineCount, visible: model.visible) { model.seek(line: $0) }
                        .hairline(.leading)
                }
            }
        }
    }
}

struct EditorRepresentable: NSViewRepresentable {
    let core: EditorCore
    let palette: Palette
    var wrap = false

    func makeNSView(context: Context) -> NSScrollView { core.scroll }

    func updateNSView(_ view: NSScrollView, context: Context) {
        core.apply(palette: palette)
        core.setWrap(wrap)
    }
}

struct GutterRepresentable: NSViewRepresentable {
    let core: EditorCore

    func makeNSView(context: Context) -> EditorGutterView { core.gutter }

    func updateNSView(_ view: EditorGutterView, context: Context) {}
}
