import Foundation
@preconcurrency import OrreryFFI

public enum SyntaxScope: UInt8, Sendable, CaseIterable {
    case keyword, string, number, comment, type, function, variable, punct
}

public struct ScopedSpan: Sendable, Equatable {
    public var start: Int
    public var end: Int
    public var scope: SyntaxScope

    public init(_ start: Int, _ end: Int, _ scope: SyntaxScope) {
        self.start = start
        self.end = end
        self.scope = scope
    }
}

public enum SyntaxBridge {
    public static func languageName(path: String) -> String? {
        let name = (path as NSString).lastPathComponent.lowercased()
        let ext = (name as NSString).pathExtension
        for key in [ext, name] where !key.isEmpty && OrreryFFI.syntaxSupports(lang: key) { return key }
        return nil
    }

    public static func withinLimit(_ text: String) -> Bool { OrreryFFI.syntaxWithinLimit(text: text) }

    public static func spans(lang: String, text: String, range: NSRange) -> [ScopedSpan] {
        let hi = range.location + range.length
        return map(OrreryFFI.syntaxSpans(lang: lang, text: text, start: UInt32(clamping: range.location), end: UInt32(clamping: hi)))
    }

    static func map(_ raw: [SyntaxSpanDto]) -> [ScopedSpan] {
        raw.compactMap { d in
            SyntaxScope(rawValue: d.scope).map { ScopedSpan(Int(d.start), Int(d.end), $0) }
        }
    }
}

public final class IncrementalHighlighter: @unchecked Sendable {
    private let core: OrreryFFI.SyntaxHighlighter

    public init(lang: String) {
        core = OrreryFFI.SyntaxHighlighter(lang: lang)
    }

    public var isSupported: Bool { core.isSupported() }
    public var isLimited: Bool { core.isLimited() }

    public func setText(_ text: String) { core.setText(text: text) }

    @discardableResult
    public func edit(_ range: NSRange, replacement: String) -> Bool {
        core.edit(startUtf16: UInt32(clamping: range.location), oldLenUtf16: UInt32(clamping: range.length), replacement: replacement)
    }

    public func highlight(_ range: NSRange) -> [ScopedSpan] {
        SyntaxBridge.map(core.highlight(startUtf16: UInt32(clamping: range.location), endUtf16: UInt32(clamping: range.location + range.length)))
    }
}
