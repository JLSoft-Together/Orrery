import Foundation

public enum SymbolKind: Sendable, Equatable {
    case klass, function, method, type, heading, key, selector
}

public struct OutlineItem: Sendable, Equatable {
    public var name: String
    public var kind: SymbolKind
    public var line: Int
    public var depth: Int
}

public enum CodeOutline {
    static let maxLines = 5000
    static let maxItems = 2000
    static let keywords: Set<String> = ["if", "for", "while", "switch", "catch", "return", "function", "else", "do", "try", "new", "throw", "await", "typeof", "super", "this", "when", "synchronized"]

    private struct Rule: @unchecked Sendable {
        let re: NSRegularExpression
        let kind: SymbolKind
        var name = 1
        var python = false
    }

    private static func rule(_ src: String, _ kind: SymbolKind, name: Int = 1, python: Bool = false) -> Rule {
        Rule(re: try! NSRegularExpression(pattern: src), kind: kind, name: name, python: python)
    }

    private static let script = [
        rule(#"^\s*(?:export\s+)?(?:default\s+)?(?:abstract\s+)?class\s+([A-Za-z_$][\w$]*)"#, .klass),
        rule(#"^\s*(?:export\s+)?(?:default\s+)?(?:async\s+)?function\s*\*?\s*([A-Za-z_$][\w$]*)"#, .function),
        rule(#"^\s*(?:export\s+)?(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*(?::[^=]+)?=\s*(?:async\s+)?(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*(?::[^=]+)?=>"#, .function),
        rule(#"^\s*(?:export\s+)?(?:declare\s+)?(?:interface|type|enum)\s+([A-Za-z_$][\w$]*)"#, .type),
        rule(#"^\s+(?:(?:public|private|protected|static|async|readonly|override|get|set)\s+)*\*?([A-Za-z_$][\w$]*)\s*(?:<[^>]*>)?\s*\([^)]*\)\s*(?::[^{]+)?\{\s*$"#, .method),
    ]

    private static let python = [
        rule(#"^\s*class\s+([A-Za-z_]\w*)"#, .klass),
        rule(#"^(\s*)(?:async\s+)?def\s+([A-Za-z_]\w*)"#, .function, name: 2, python: true),
    ]

    private static let compiled = [
        rule(#"^\s*(?:@\w+\s+)*(?:(?:public|private|protected|internal|static|final|abstract|sealed|open|data|enum|inner|annotation|value|partial)\s+)*(?:class|interface|enum|object|struct|record|trait|mixin|extension)\s+([A-Za-z_]\w*)"#, .klass),
        rule(#"^\s*(?:(?:public|private|protected|internal|override|open|suspend|inline|operator|infix|tailrec|static|final|abstract)\s+)*fun\s+(?:<[^>]*>\s*)?(?:[\w.]+\.)?([A-Za-z_]\w*)\s*\("#, .function),
        rule(#"^\s*(?:(?:public|private|fileprivate|internal|open|override|static|class|mutating)\s+)*func\s+([A-Za-z_]\w*)"#, .function),
        rule(#"^func\s+(?:\([^)]*\)\s*)?([A-Za-z_]\w*)"#, .function),
        rule(#"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:unsafe\s+)?fn\s+([A-Za-z_]\w*)"#, .function),
        rule(#"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:impl(?:<[^>]*>)?\s+([\w:<>]+)|type\s+([A-Za-z_]\w*)\s+(?:struct|interface))"#, .type),
        rule(#"^\s+(?:(?:public|private|protected|internal|static|final|abstract|synchronized|override|async|virtual|native|Future<[^>]*>)\s+)*[\w<>\[\],.?]+\s+([A-Za-z_]\w*)\s*\([^;]*$"#, .method),
    ]

    private static let css = [
        rule(#"^([^\s@}/][^{]*?)\s*\{"#, .selector),
        rule(#"^(@(?:media|supports|keyframes|layer)[^{]*?)\s*\{"#, .selector),
    ]

    private static let yaml = [rule(#"^([A-Za-z_"'][^:#]*?):(?:\s|$)"#, .key)]
    private static let markdown = [rule(#"^(#{1,6})\s+(.+?)\s*#*\s*$"#, .heading, name: 2)]
    private static let jsonKey = rule(#"^(\s*)"((?:[^"\\]|\\.)+)"\s*:"#, .key, name: 2)

    public static func grammar(_ path: String) -> String? {
        switch (path as NSString).pathExtension.lowercased() {
        case "js", "mjs", "cjs", "jsx", "ts", "mts", "cts", "tsx", "vue", "svelte": "script"
        case "py", "pyw": "python"
        case "java", "kt", "kts", "dart", "cs", "swift", "go", "rs", "gradle", "groovy", "scala": "compiled"
        case "css", "scss", "less": "css"
        case "yml", "yaml": "yaml"
        case "md", "markdown", "mdown": "markdown"
        case "json", "jsonc": "json"
        default: nil
        }
    }

    static func split(_ text: String) -> [String] {
        var out: [String] = []
        var line = String.UnicodeScalarView()
        var afterReturn = false
        for c in text.unicodeScalars {
            if c == "\n", afterReturn {
                afterReturn = false
                continue
            }
            afterReturn = c == "\r"
            if c == "\n" || c == "\r" {
                out.append(String(line))
                line = String.UnicodeScalarView()
                if out.count >= maxLines { return out }
            } else {
                line.append(c)
            }
        }
        out.append(String(line))
        return out
    }

    private static func groups(_ r: Rule, _ line: String) -> [String?]? {
        let ns = line as NSString
        guard let m = r.re.firstMatch(in: line, range: NSRange(location: 0, length: ns.length)) else { return nil }
        return (0..<m.numberOfRanges).map { i in m.range(at: i).location == NSNotFound ? nil : ns.substring(with: m.range(at: i)) }
    }

    private static func indent(_ line: String) -> Int {
        line.prefix { $0 == " " || $0 == "\t" }.reduce(0) { $0 + ($1 == "\t" ? 4 : 1) }
    }

    private static func unquoted(_ name: String) -> String {
        var n = Substring(name)
        if n.first == "\"" || n.first == "'" { n = n.dropFirst() }
        if n.last == "\"" || n.last == "'" { n = n.dropLast() }
        return String(n)
    }

    public static func items(path: String, text: String) -> [OutlineItem]? {
        guard let g = grammar(path) else { return nil }
        let lines = split(text)
        if g == "json" { return jsonKeys(lines) }
        let rules = switch g {
        case "script": script
        case "python": python
        case "compiled": compiled
        case "css": css
        case "yaml": yaml
        default: markdown
        }
        let cLike = !["markdown", "yaml", "python"].contains(g)
        var out: [OutlineItem] = []
        var indents: [Int] = []
        var inComment = false
        for (i, line) in lines.enumerated() {
            if out.count >= maxItems { break }
            if cLike {
                if inComment {
                    if line.contains("*/") { inComment = false }
                    continue
                }
                let t = line.drop { $0.isWhitespace }
                if t.hasPrefix("/*"), !line.contains("*/") {
                    inComment = true
                    continue
                }
                if t.hasPrefix("//") || t.hasPrefix("*") { continue }
            }
            for r in rules {
                guard let m = groups(r, line) else { continue }
                let raw = m[r.name] ?? (r.name == 1 && m.count > 2 ? m[2] : nil)
                let name = raw.map { unquoted($0.trimmingCharacters(in: .whitespacesAndNewlines)) } ?? ""
                if name.isEmpty || keywords.contains(name) { break }
                let kind = r.python && !(m[1] ?? "").isEmpty ? SymbolKind.method : r.kind
                let depth: Int
                if g == "markdown" {
                    depth = max((m[1]?.count ?? 1) - 1, 0)
                } else {
                    let ind = indent(line)
                    while let last = indents.last, last >= ind { indents.removeLast() }
                    depth = indents.count
                    indents.append(ind)
                }
                out.append(OutlineItem(name: name, kind: kind, line: i + 1, depth: depth))
                break
            }
        }
        return out
    }

    private static func jsonKeys(_ lines: [String]) -> [OutlineItem] {
        let keyed = lines.enumerated().compactMap { i, l in groups(jsonKey, l).map { (i, $0[1]?.utf16.count ?? 0, $0[2] ?? "") } }
        guard let top = keyed.map(\.1).min() else { return [] }
        return keyed.filter { $0.1 == top }.prefix(maxItems).map { OutlineItem(name: $0.2, kind: .key, line: $0.0 + 1, depth: 0) }
    }

    static func isWordCharacter(_ c: Character) -> Bool { c.isLetter || c.isNumber || c == "_" || c == "$" }

    public static func word(in text: String, at utf16Offset: Int) -> String? {
        let ns = text as NSString
        guard utf16Offset >= 0, utf16Offset <= ns.length else { return nil }
        let line = ns.lineRange(for: NSRange(location: utf16Offset, length: 0))
        let head = ns.substring(with: NSRange(location: line.location, length: utf16Offset - line.location))
        let tail = ns.substring(with: NSRange(location: utf16Offset, length: NSMaxRange(line) - utf16Offset))
        let word = String(head.reversed().prefix(while: isWordCharacter).reversed()) + String(tail.prefix(while: isWordCharacter))
        return word.isEmpty || word.utf16.count > 200 ? nil : word
    }

    public static func declarationQuery(_ word: String) -> String {
        let escaped = word.map { ".*+?^${}()|[]\\".contains($0) ? "\\\($0)" : String($0) }.joined()
        let keys = "function|class|def|fun|func|fn|const|let|var|val|interface|type|enum|struct"
        return "(^|[^A-Za-z0-9_$])(\(keys))[[:space:]]+\(escaped)($|[^A-Za-z0-9_$])"
    }
}
