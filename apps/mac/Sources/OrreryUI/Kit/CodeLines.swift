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

    public init(id: Int, gutter: String, gutter2: String? = nil, text: String, tone: CodeLineTone = .plain, marks: [Range<Int>] = []) {
        self.id = id
        self.gutter = gutter
        self.gutter2 = gutter2
        self.text = text
        self.tone = tone
        self.marks = marks
    }
}

public struct CodeLines: View {
    let lines: [CodeLine]
    let twoGutters: Bool
    let current: Int?
    let currentMark: Range<Int>?

    public init(_ lines: [CodeLine], twoGutters: Bool = false, current: Int? = nil, currentMark: Range<Int>? = nil) {
        self.lines = lines
        self.twoGutters = twoGutters
        self.current = current
        self.currentMark = currentMark
    }

    public var body: some View {
        ScrollViewReader { proxy in
            ScrollView(.vertical) {
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(lines) { line in
                        CodeLineRow(line: line, twoGutters: twoGutters, current: line.id == current ? currentMark : nil)
                    }
                }
                .padding(.vertical, Space.sm)
            }
            .onChange(of: current) { _, id in
                if let id { proxy.scrollTo(id, anchor: .center) }
            }
        }
        .textSelection(.enabled)
    }
}

struct CodeLineRow: View {
    @Environment(ThemeStore.self) private var theme
    let line: CodeLine
    let twoGutters: Bool
    let current: Range<Int>?

    var body: some View {
        let p = theme.palette
        HStack(alignment: .firstTextBaseline, spacing: Space.md) {
            gutter(line.gutter)
            if twoGutters { gutter(line.gutter2 ?? "") }
            Text(attributed(p))
                .font(TypeStyle.mono.font)
                .foregroundStyle(ink(p).color)
                .frame(maxWidth: .infinity, alignment: .leading)
                .fixedSize(horizontal: false, vertical: true)
        }
        .padding(.horizontal, Space.md)
        .frame(minHeight: Size.codeRow)
        .background(background(p).color)
    }

    private func gutter(_ s: String) -> some View {
        Text(s)
            .font(TypeStyle.monoSmall.font)
            .foregroundStyle(p3.color)
            .frame(width: Size.gutter, alignment: .trailing)
            .accessibilityHidden(true)
    }

    private var p3: RGBA { theme.palette.ink3 }

    private func ink(_ p: Palette) -> RGBA {
        switch line.tone {
        case .hunk: p.accent
        case .meta: p.ink3
        default: p.ink
        }
    }

    private func background(_ p: Palette) -> RGBA {
        switch line.tone {
        case .added: p.done.with(alpha: 0.14)
        case .removed: p.error.with(alpha: 0.14)
        case .hunk: p.accent.with(alpha: 0.08)
        case .plain, .meta: current != nil ? p.waiting.with(alpha: 0.08) : RGBA(0, alpha: 0)
        }
    }

    private func attributed(_ p: Palette) -> AttributedString {
        var s = AttributedString(line.text.isEmpty ? " " : line.text)
        guard !line.marks.isEmpty, !line.text.isEmpty else { return s }
        let count = line.text.count
        for m in line.marks where m.lowerBound < count {
            let lo = s.index(s.startIndex, offsetByCharacters: m.lowerBound)
            let hi = s.index(s.startIndex, offsetByCharacters: min(m.upperBound, count))
            s[lo..<hi].backgroundColor = (m == current ? p.waiting.with(alpha: 0.75) : p.waiting.with(alpha: 0.3)).color
        }
        return s
    }
}
