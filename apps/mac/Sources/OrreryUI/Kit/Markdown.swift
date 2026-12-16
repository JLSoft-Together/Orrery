import SwiftUI
import OrreryBridge

public struct MarkdownLink: Equatable, Sendable {
    public let text: String
    public let href: String
}

public enum MarkdownModel {
    public static func blocks(_ src: String) -> [MdBlockDto] { KitGeomBridge.markdown(src) }

    public static func plain(_ spans: [MdSpanDto]) -> String { spans.map(\.text).joined() }

    public static func links(_ spans: [MdSpanDto]) -> [MarkdownLink] {
        spans.compactMap { s in s.href.map { MarkdownLink(text: s.text, href: $0) } }
    }

    public static func allLinks(_ blocks: [MdBlockDto]) -> [MarkdownLink] {
        blocks.flatMap { b -> [MarkdownLink] in
            switch b {
            case .heading(_, _, let s), .para(let s), .quote(let s): links(s)
            case .list(let items): items.flatMap { links($0.spans) }
            case .table(let head, let rows, _): (head + rows.flatMap { $0 }).flatMap(links)
            case .code, .rule: []
            }
        }
    }

    public static func weights(_ block: MdBlockDto) -> [Double] {
        if case .table(_, _, let w) = block { return w }
        return []
    }

    public static func attributed(_ spans: [MdSpanDto], size: CGFloat, weight: NSFont.Weight, palette p: Palette) -> AttributedString {
        var out = AttributedString()
        for s in spans where !s.text.isEmpty {
            var run = AttributedString(s.text)
            var font = s.code ? Font(Fonts.code(size: size - 1, scaled: false)) : Font(Fonts.ui(size: size, weight: s.bold ? .semibold : weight))
            if s.italic { font = font.italic() }
            run.font = font
            if s.code {
                run.backgroundColor = p.line2.color
                run.foregroundColor = p.accent.color
            }
            if let href = s.href, let url = URL(string: href) {
                run.link = url
                run.foregroundColor = p.accent.color
                run.underlineStyle = .single
            }
            out += run
        }
        return out
    }
}

struct WeightedRow: Layout {
    let weights: [Double]

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? 0
        let h = zip(subviews, columns(width)).map { $0.sizeThatFits(ProposedViewSize(width: $1, height: nil)).height }.max() ?? 0
        return CGSize(width: width, height: h)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var x = bounds.minX
        for (view, w) in zip(subviews, columns(bounds.width)) {
            view.place(at: CGPoint(x: x, y: bounds.minY), anchor: .topLeading, proposal: ProposedViewSize(width: w, height: bounds.height))
            x += w
        }
    }

    func columns(_ total: CGFloat) -> [CGFloat] {
        let sum = weights.reduce(0, +)
        guard sum > 0 else { return [] }
        return weights.map { total * CGFloat($0 / sum) }
    }
}

public struct KitMarkdown: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.shape) private var shape
    let name: String
    let blocks: [MdBlockDto]

    public init(_ src: String, name: String) {
        self.name = name
        blocks = MarkdownModel.blocks(src)
    }

    public init(blocks: [MdBlockDto], name: String) {
        self.name = name
        self.blocks = blocks
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.lg) {
            ForEach(Array(blocks.enumerated()), id: \.offset) { i, b in block(i, b) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(L.s("kit.markdown.label"))
        .kitID("markdown", name)
    }

    private func text(_ spans: [MdSpanDto], size: CGFloat = 13, weight: NSFont.Weight = .regular, tone: Tone = .primary) -> some View {
        Text(MarkdownModel.attributed(spans, size: size, weight: weight, palette: theme.palette))
            .foregroundStyle(tone.rgba(theme.palette).color)
            .tint(theme.palette.accent.color)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
    }

    @ViewBuilder
    private func block(_ i: Int, _ b: MdBlockDto) -> some View {
        let p = theme.palette
        switch b {
        case .heading(_, let scale, let spans):
            text(spans, size: 13 * CGFloat(scale), weight: .semibold)
                .accessibilityAddTraits(.isHeader)
                .kitID("markdown", name, part: "\(i).heading")
        case .para(let spans):
            text(spans)
        case .quote(let spans):
            text(spans, tone: .secondary)
                .padding(.leading, Space.xl)
                .overlay(alignment: .leading) { Rectangle().fill(p.line2.color).frame(width: 2) }
        case .rule:
            Rectangle().fill(p.line.color).frame(height: Size.seam).accessibilityHidden(true)
        case .code(_, let lines):
            VStack(alignment: .leading, spacing: 0) {
                ForEach(Array(lines.enumerated()), id: \.offset) { _, l in
                    KitText(l.isEmpty ? " " : l, .mono).fixedSize()
                }
            }
            .padding(.horizontal, Space.lg)
            .padding(.vertical, Space.md)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(p.canvas.color, in: shape.control)
            .overlay(shape.control.strokeBorder(p.line.color, lineWidth: Size.seam))
            .clipShape(shape.control)
            .accessibilityElement()
            .accessibilityLabel(L.s("kit.markdown.code"))
            .accessibilityValue(lines.joined(separator: "\n"))
            .kitID("markdown", name, part: "\(i).code")
        case .list(let items):
            VStack(alignment: .leading, spacing: Space.xs) {
                ForEach(Array(items.enumerated()), id: \.offset) { _, it in
                    HStack(alignment: .firstTextBaseline, spacing: Space.md) {
                        KitText(it.marker, .body, tone: .secondary).frame(minWidth: Space.x3, alignment: .trailing)
                        text(it.spans)
                    }
                }
            }
        case .table(let head, let rows, let weights):
            VStack(spacing: 0) {
                row(head, weights, bold: true).background(p.hover.color)
                ForEach(Array(rows.enumerated()), id: \.offset) { _, r in
                    Rectangle().fill(p.line.color).frame(height: Size.seam)
                    row(r, weights, bold: false)
                }
            }
            .overlay(shape.control.strokeBorder(p.line.color, lineWidth: Size.seam))
            .clipShape(shape.control)
            .accessibilityElement(children: .contain)
            .accessibilityLabel(L.s("kit.markdown.table"))
            .kitID("markdown", name, part: "\(i).table")
        }
    }

    private func row(_ cells: [[MdSpanDto]], _ weights: [Double], bold: Bool) -> some View {
        WeightedRow(weights: weights) {
            ForEach(Array(cells.enumerated()), id: \.offset) { _, c in
                text(c, size: 12, weight: bold ? .semibold : .regular)
                    .padding(.horizontal, Space.md)
                    .padding(.vertical, Space.xs)
            }
        }
    }
}
