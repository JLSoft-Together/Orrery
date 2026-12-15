import Foundation

public enum SyntaxLanguage: String, Sendable, CaseIterable {
    case swift, kotlin, rust, typescript, javascript, json, markdown, yaml

    public static func detect(path: String) -> SyntaxLanguage? {
        switch (path as NSString).pathExtension.lowercased() {
        case "swift": .swift
        case "kt", "kts": .kotlin
        case "rs": .rust
        case "ts", "tsx", "mts", "cts": .typescript
        case "js", "jsx", "mjs", "cjs": .javascript
        case "json", "jsonc", "xcstrings", "jsonl": .json
        case "md", "markdown", "mdx": .markdown
        case "yml", "yaml": .yaml
        default: nil
        }
    }

    var rules: SyntaxRules? {
        switch self {
        case .swift: SyntaxRules(keywords: SyntaxRules.swiftWords, single: false, template: false, triple: true, attributes: true)
        case .kotlin: SyntaxRules(keywords: SyntaxRules.kotlinWords, single: true, template: false, triple: true, attributes: true)
        case .rust: SyntaxRules(keywords: SyntaxRules.rustWords, single: false, template: false, triple: false, attributes: false, macros: true)
        case .typescript: SyntaxRules(keywords: SyntaxRules.tsWords, single: true, template: true, triple: false, attributes: true)
        case .javascript: SyntaxRules(keywords: SyntaxRules.jsWords, single: true, template: true, triple: false, attributes: true)
        case .json, .markdown, .yaml: nil
        }
    }
}

public enum SyntaxKind: UInt8, Sendable {
    case plain, keyword, string, comment, number, type, function, key
}

public struct SyntaxSpan: Sendable, Equatable {
    public var start: Int
    public var end: Int
    public var kind: SyntaxKind

    public init(_ start: Int, _ end: Int, _ kind: SyntaxKind) {
        self.start = start
        self.end = end
        self.kind = kind
    }
}

public enum SyntaxState {
    public static let normal: UInt8 = 0
    public static let block: UInt8 = 1
    public static let triple: UInt8 = 2
    public static let fence: UInt8 = 3
    public static let template: UInt8 = 4
}

struct SyntaxRules: Sendable {
    let keywords: Set<String>
    let single: Bool
    let template: Bool
    let triple: Bool
    let attributes: Bool
    var macros = false

    static let swiftWords: Set<String> = [
        "actor", "any", "as", "associatedtype", "async", "await", "break", "case", "catch", "class", "continue", "default", "defer",
        "deinit", "do", "else", "enum", "extension", "fallthrough", "false", "fileprivate", "final", "for", "func", "guard", "if",
        "import", "in", "init", "inout", "internal", "is", "let", "mutating", "nil", "nonisolated", "open", "operator", "override",
        "private", "protocol", "public", "repeat", "rethrows", "return", "self", "Self", "some", "static", "struct", "subscript",
        "super", "switch", "throw", "throws", "true", "try", "typealias", "var", "weak", "where", "while", "lazy", "unowned",
    ]
    static let kotlinWords: Set<String> = [
        "abstract", "as", "break", "by", "catch", "class", "companion", "const", "continue", "data", "do", "else", "enum", "false",
        "final", "finally", "for", "fun", "if", "import", "in", "init", "inline", "interface", "internal", "is", "lateinit", "null",
        "object", "open", "operator", "override", "package", "private", "protected", "public", "reified", "return", "sealed",
        "super", "suspend", "this", "throw", "true", "try", "typealias", "val", "var", "vararg", "when", "where", "while",
    ]
    static let rustWords: Set<String> = [
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "if",
        "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct",
        "super", "trait", "true", "type", "unsafe", "use", "where", "while",
    ]
    static let jsWords: Set<String> = [
        "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete", "do", "else",
        "export", "extends", "false", "finally", "for", "from", "function", "if", "import", "in", "instanceof", "let", "new", "null",
        "of", "return", "static", "super", "switch", "this", "throw", "true", "try", "typeof", "undefined", "var", "void", "while",
        "yield",
    ]
    static let tsWords: Set<String> = jsWords.union([
        "abstract", "any", "as", "boolean", "declare", "enum", "implements", "interface", "keyof", "namespace", "never", "number",
        "private", "protected", "public", "readonly", "satisfies", "string", "type", "unknown",
    ])
}
