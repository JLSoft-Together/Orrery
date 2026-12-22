import SwiftUI
import AppKit

struct CodeLineRow: View {
    @Environment(ThemeStore.self) private var theme
    let line: CodeLine
    let style: CodeLineStyle
    let current: Range<Int>?
    let selected: Bool
    let onSelect: ((Int, Bool) -> Void)?
    var natural: (CGFloat) -> Void = { _ in }
    @Environment(\.codeRowProbe) private var probe
    @State private var hovering = false

    var body: some View {
        let p = theme.palette
        let tint = background(p)
        let gutterFill = gutterTint(p)
        HStack(alignment: .firstTextBaseline, spacing: Space.md) {
            if let notes = style.notes { note(notes, p) }
            gutters(p)
            text(p).padding(.leading, style.actionWidth)
        }
        .padding(.horizontal, Space.md)
        .frame(minHeight: Dim.CodeView.row)
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { natural($0) }
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(alignment: .leading) {
            HStack(spacing: 0) {
                Rectangle().fill(gutterFill.color).frame(width: CodeRowMetrics.gutterWidth(twoGutters: style.twoGutters, action: style.actionWidth) + (style.notes == nil ? 0 : Size.blame + Space.md))
                Rectangle().fill(tint.color)
            }
        }
        .overlay(alignment: .leading) {
            if selected { Rectangle().fill(p.accent.color).frame(width: Space.xxs) }
        }
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { w in probe?.report(line.id, w) }
        .onHover { hovering = $0 }
        .typeTracked()
        .id(line.id)
    }

    private func gutterTint(_ p: Palette) -> RGBA {
        if selected { return p.accent.with(alpha: Dim.DiffTint.noteGutter) }
        switch line.tone {
        case .added: return p.done.with(alpha: Dim.DiffAlpha.value(.added, .gutter, dark: p.isDark))
        case .removed: return p.error.with(alpha: Dim.DiffAlpha.value(.removed, .gutter, dark: p.isDark))
        case .hunk: return p.accent.with(alpha: 0.08)
        case .plain, .meta: return background(p)
        }
    }

    @ViewBuilder private func gutters(_ p: Palette) -> some View {
        let label = HStack(spacing: Space.md) {
            gutter(line.gutter, p)
            if style.twoGutters { gutter(line.gutter2 ?? "", p) }
        }
        if let onSelect, line.tone != .meta, line.tone != .hunk {
            Button { onSelect(line.id, NSEvent.modifierFlags.contains(.shift)) } label: {
                label
                    .overlay(alignment: .leading) {
                        if hovering && !selected {
                            KitIcon(.plus, size: .sm, tone: .accent)
                                .padding(Space.xxs)
                                .background(p.accent.with(alpha: 0.16).color, in: RoundedRectangle(cornerRadius: Radius.control))
                                .offset(x: -Space.sm)
                                .accessibilityIdentifier("kit.diff.note.add.\(line.id)")
                        }
                    }
                    .contentShape(Rectangle())
            }
                .buttonStyle(.plain)
                .help(L.s("comments.add.help"))
                .accessibilityLabel(L.f("code.select.line", line.gutter2 ?? line.gutter))
        } else {
            label.accessibilityHidden(true)
        }
    }

    private func note(_ notes: [CodeNote], _ p: Palette) -> some View {
        let note = notes.indices.contains(line.id) ? notes[line.id] : nil
        return Text(note?.text.isEmpty == false ? note?.text ?? "" : " ")
            .font(TypeStyle.monoSmall.font)
            .foregroundStyle(p.ink3.color)
            .lineLimit(1)
            .frame(width: Size.blame, alignment: .leading)
            .help(note?.tip ?? "")
            .accessibilityLabel(note?.tip ?? "")
    }

    private func gutter(_ s: String, _ p: Palette) -> some View {
        Text(s)
            .font(TypeStyle.monoSmall.font)
            .foregroundStyle((selected ? p.accent : p.ink3).color)
            .frame(width: Size.gutter, alignment: .trailing)
    }

    @ViewBuilder private func text(_ p: Palette) -> some View {
        let t = Text(attributed(p)).font(TypeStyle.mono.font).foregroundStyle(ink(p).color)
        if style.wrap {
            t.frame(maxWidth: .infinity, alignment: .leading).fixedSize(horizontal: false, vertical: true)
        } else {
            t.lineLimit(1).fixedSize(horizontal: true, vertical: false)
        }
    }

    private func ink(_ p: Palette) -> RGBA {
        switch line.tone {
        case .hunk: p.accent
        case .meta: p.ink3
        default: p.ink
        }
    }

    private func background(_ p: Palette) -> RGBA {
        if selected { return p.accent.with(alpha: Dim.DiffTint.noteSelect) }
        switch line.tone {
        case .added: return p.done.with(alpha: Dim.DiffAlpha.value(.added, .background, dark: p.isDark))
        case .removed: return p.error.with(alpha: Dim.DiffAlpha.value(.removed, .background, dark: p.isDark))
        case .hunk: return p.accent.with(alpha: 0.08)
        case .plain, .meta: return current != nil ? p.waiting.with(alpha: 0.08) : RGBA(0, alpha: 0)
        }
    }

    private func attributed(_ p: Palette) -> AttributedString {
        let highlight = line.tone == .hunk || line.tone == .meta ? nil : style.language
        var s: AttributedString
        if line.text.isEmpty {
            s = AttributedString(" ")
        } else if let engine = style.syntax, line.tone != .hunk, line.tone != .meta {
            s = engine.attributed(line: line.id, text: line.text, palette: p.syntax)
        } else {
            s = SyntaxHighlight.attributed(line.text, language: highlight, state: line.state, palette: p.syntax)
        }
        guard !line.text.isEmpty, !line.marks.isEmpty || !line.wordMarks.isEmpty else { return s }
        let count = s.characters.count
        let wordAlpha = Dim.DiffAlpha.value(line.tone == .removed ? .removed : .added, .word, dark: p.isDark)
        let wordTint = line.tone == .removed ? p.error.with(alpha: wordAlpha) : p.done.with(alpha: wordAlpha)
        for m in line.wordMarks where m.lowerBound < count {
            let lo = s.index(s.startIndex, offsetByCharacters: m.lowerBound)
            let hi = s.index(s.startIndex, offsetByCharacters: min(m.upperBound, count))
            s[lo..<hi].backgroundColor = wordTint.color
        }
        for m in line.marks where m.lowerBound < count {
            let lo = s.index(s.startIndex, offsetByCharacters: m.lowerBound)
            let hi = s.index(s.startIndex, offsetByCharacters: min(m.upperBound, count))
            s[lo..<hi].backgroundColor = (m == current ? p.waiting.with(alpha: 0.75) : p.waiting.with(alpha: 0.3)).color
        }
        return s
    }
}

extension EnvironmentValues {
    @Entry public var codeRowProbe: CodeRowProbe? = nil
}

@MainActor
public final class CodeRowProbe {
    public let report: (Int, CGFloat) -> Void

    public init(_ report: @escaping (Int, CGFloat) -> Void) {
        self.report = report
    }
}
