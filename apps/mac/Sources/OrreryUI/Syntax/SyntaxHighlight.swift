import SwiftUI

public enum SyntaxHighlight {
    public static func color(_ kind: SyntaxKind, _ p: SyntaxPalette) -> RGBA? {
        switch kind {
        case .plain: nil
        case .keyword: p.keyword
        case .string: p.string
        case .comment: p.comment
        case .number: p.number
        case .type, .key: p.type
        case .function: p.function
        }
    }

    public static func attributed(_ text: String, language: SyntaxLanguage?, state: UInt8, palette: SyntaxPalette) -> AttributedString {
        guard let language, !text.isEmpty else { return AttributedString(text) }
        let spans = SyntaxTokenizer.tokenize(text, language, state: state).spans
        guard !spans.isEmpty else { return AttributedString(text) }
        let b = Array(text.utf8)
        var out = AttributedString()
        var pos = 0
        for s in spans where s.start >= pos && s.end <= b.count && s.start < s.end {
            if s.start > pos { out += AttributedString(String(decoding: b[pos..<s.start], as: UTF8.self)) }
            var seg = AttributedString(String(decoding: b[s.start..<s.end], as: UTF8.self))
            if let c = color(s.kind, palette) { seg.foregroundColor = c.color }
            out += seg
            pos = s.end
        }
        if pos < b.count { out += AttributedString(String(decoding: b[pos...], as: UTF8.self)) }
        return out
    }
}
