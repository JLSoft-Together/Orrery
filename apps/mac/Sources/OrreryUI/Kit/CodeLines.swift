import SwiftUI

public enum CodeLineTone: Sendable, Equatable {
    case plain, added, removed, hunk, meta
}

public struct CodeLine: Sendable, Equatable, Identifiable {
    public var id: Int
    public var gutter: String
    public var gutter2: String?
    public var text: String
    public var tone: CodeLineTone
    public var marks: [Range<Int>]
    public var state: UInt8
    public var wordMarks: [Range<Int>]

    public init(id: Int, gutter: String, gutter2: String? = nil, text: String, tone: CodeLineTone = .plain, marks: [Range<Int>] = [], state: UInt8 = 0, wordMarks: [Range<Int>] = []) {
        self.wordMarks = wordMarks
        self.id = id
        self.gutter = gutter
        self.gutter2 = gutter2
        self.text = text
        self.tone = tone
        self.marks = marks
        self.state = state
    }
}

public struct CodeNote: Sendable, Equatable {
    public var text: String
    public var tip: String

    public init(text: String, tip: String) {
        self.text = text
        self.tip = tip
    }
}

public struct CodeLineStyle: Sendable, Equatable {
    public var notes: [CodeNote]?
    public var language: SyntaxLanguage?
    public var wrap: Bool
    public var twoGutters: Bool
    public var syntax: CodeSyntax?
    public var actionWidth: CGFloat

    public init(language: SyntaxLanguage? = nil, wrap: Bool = true, twoGutters: Bool = false, syntax: CodeSyntax? = nil, actionWidth: CGFloat = 0) {
        self.actionWidth = actionWidth
        self.language = language
        self.wrap = wrap
        self.twoGutters = twoGutters
        self.syntax = syntax
    }
}

public struct CodeLines<Below: View>: View {
    let lines: [CodeLine]
    let style: CodeLineStyle
    let current: Int?
    let currentMark: Range<Int>?
    let selection: ClosedRange<Int>?
    let top: Binding<Int?>?
    let onSelect: ((Int, Bool) -> Void)?
    let below: (CodeLine) -> Below

    public init(
        _ lines: [CodeLine], style: CodeLineStyle = CodeLineStyle(), current: Int? = nil, currentMark: Range<Int>? = nil,
        selection: ClosedRange<Int>? = nil, top: Binding<Int?>? = nil, onSelect: ((Int, Bool) -> Void)? = nil, @ViewBuilder below: @escaping (CodeLine) -> Below
    ) {
        self.lines = lines
        self.style = style
        self.current = current
        self.currentMark = currentMark
        self.selection = selection
        self.top = top
        self.onSelect = onSelect
        self.below = below
    }

    @State private var contentWidth: CGFloat = 0

    public var body: some View {
        GeometryReader { geo in
            ScrollViewReader { proxy in
                ScrollView(style.wrap ? .vertical : [.vertical, .horizontal]) {
                    LazyVStack(alignment: .leading, spacing: 0) {
                        ForEach(lines) { line in
                            VStack(alignment: .leading, spacing: 0) {
                                CodeLineRow(
                                    line: line, style: style, current: line.id == current ? currentMark : nil,
                                    selected: selection?.contains(line.id) ?? false, onSelect: onSelect,
                                    natural: { w in if !style.wrap, w > contentWidth { contentWidth = w } }
                                )
                                below(line)
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                        }
                    }
                    .scrollTargetLayout()
                    .padding(.vertical, Space.sm)
                    .frame(width: CodeRowMetrics.rowWidth(viewport: geo.size.width, content: contentWidth, wrap: style.wrap), alignment: .leading)
                }
                .scrollPosition(id: top ?? .constant(nil), anchor: .top)
                .onAppear { if let current { proxy.scrollTo(current, anchor: .center) } }
                .onChange(of: current) { _, id in
                    if let id { proxy.scrollTo(id, anchor: .center) }
                }
                .onChange(of: style.wrap) { contentWidth = 0 }
            }
        }
        .textSelection(.enabled)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("kit.code.label"))
    }
}

public enum CodeRowMetrics {
    public static func rowWidth(viewport: CGFloat, content: CGFloat, wrap: Bool) -> CGFloat {
        wrap ? max(viewport, 0) : max(viewport, content, 0)
    }

    public static func gutterWidth(twoGutters: Bool, action: CGFloat = 0) -> CGFloat {
        let count: CGFloat = twoGutters ? 2 : 1
        return Space.md + Size.gutter * count + Space.md * (count - 1) + Space.md / 2 + action
    }
}

extension CodeLines where Below == EmptyView {
    public init(_ lines: [CodeLine], style: CodeLineStyle = CodeLineStyle(), current: Int? = nil, currentMark: Range<Int>? = nil) {
        self.init(lines, style: style, current: current, currentMark: currentMark) { _ in EmptyView() }
    }

    public init(_ lines: [CodeLine], twoGutters: Bool, current: Int? = nil, currentMark: Range<Int>? = nil) {
        self.init(lines, style: CodeLineStyle(twoGutters: twoGutters), current: current, currentMark: currentMark) { _ in EmptyView() }
    }
}
