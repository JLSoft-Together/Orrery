import Foundation
import OrreryBridge
import OrreryUI

public enum PreviewKind: Sendable, Equatable {
    case markdown, json, yaml

    public static func of(_ path: String) -> PreviewKind? {
        switch (path as NSString).pathExtension.lowercased() {
        case "md", "markdown", "mdown": .markdown
        case "json": .json
        case "yaml", "yml": .yaml
        default: nil
        }
    }
}

public struct JSONRow: Sendable, Equatable, Identifiable {
    public var id: Int
    public var depth: Int
    public var key: String?
    public var value: String
    public var size: Int?
}

public enum DocPreview: Sendable {
    case markdown([MdBlockDto], cut: Bool)
    case json([JSONRow], cut: Bool)
    case invalid
    case tooLarge

    public static let maxBytes = 256 * 1024
    public static let maxBlocks = 600

    public static func build(_ kind: PreviewKind, _ text: String) -> DocPreview {
        guard text.utf8.count <= maxBytes else { return .tooLarge }
        switch kind {
        case .markdown:
            let blocks = MarkdownModel.blocks(text)
            return .markdown(Array(blocks.prefix(maxBlocks)), cut: blocks.count > maxBlocks)
        case .json:
            var tree = JSONTree(text)
            return tree.parse() ? .json(tree.rows, cut: tree.cut) : .invalid
        case .yaml:
            guard let converted = FileRules.yamlTree(text) else { return .invalid }
            var tree = JSONTree(converted)
            return tree.parse() ? .json(tree.rows, cut: tree.cut) : .invalid
        }
    }

    public static func allows(_ url: URL) -> Bool {
        ["http", "https"].contains(url.scheme?.lowercased() ?? "")
    }
}

public struct JSONTree {
    public static let maxRows = 5000
    static let maxDepth = 64
    static let maxValue = 200

    private let s: [Unicode.Scalar]
    private var i = 0
    public private(set) var rows: [JSONRow] = []
    public private(set) var cut = false

    public init(_ text: String) {
        s = Array(text.unicodeScalars)
    }

    public mutating func parse() -> Bool {
        guard value(key: nil, depth: 0) else { return false }
        space()
        return i == s.count
    }

    public static func visible(_ rows: [JSONRow], collapsed: Set<Int>) -> [JSONRow] {
        var out: [JSONRow] = []
        var hiddenBelow: Int?
        for row in rows {
            if let depth = hiddenBelow, row.depth > depth { continue }
            hiddenBelow = collapsed.contains(row.id) ? row.depth : nil
            out.append(row)
        }
        return out
    }

    private mutating func space() {
        while i < s.count, s[i] == " " || s[i] == "\n" || s[i] == "\r" || s[i] == "\t" { i += 1 }
    }

    private mutating func take(_ c: Unicode.Scalar) -> Bool {
        space()
        guard i < s.count, s[i] == c else { return false }
        i += 1
        return true
    }

    private mutating func string() -> String? {
        guard take("\"") else { return nil }
        let start = i
        while i < s.count, s[i] != "\"" {
            if s[i].value < 0x20 { return nil }
            i += s[i] == "\\" ? 2 : 1
        }
        guard i < s.count else { return nil }
        var out = String.UnicodeScalarView()
        out.append(contentsOf: s[start..<min(i, start + Self.maxValue)])
        if i - start > Self.maxValue { out.append("…") }
        i += 1
        return String(out)
    }

    private mutating func add(_ row: JSONRow) -> Int? {
        guard rows.count < Self.maxRows else {
            cut = true
            return nil
        }
        rows.append(row)
        return rows.count - 1
    }

    private mutating func value(key: String?, depth: Int) -> Bool {
        guard depth <= Self.maxDepth else { return false }
        space()
        guard i < s.count else { return false }
        let id = rows.count
        switch s[i] {
        case "{", "[":
            let object = s[i] == "{"
            let close: Unicode.Scalar = object ? "}" : "]"
            i += 1
            let at = add(JSONRow(id: id, depth: depth, key: key, value: object ? "{}" : "[]", size: 0))
            var count = 0
            if !take(close) {
                repeat {
                    var child: String? = "\(count)"
                    if object {
                        guard let name = string(), take(":") else { return false }
                        child = name
                    }
                    guard value(key: child, depth: depth + 1) else { return false }
                    count += 1
                } while take(",")
                guard take(close) else { return false }
            }
            if let at { rows[at].size = count }
            return true
        case "\"":
            guard let text = string() else { return false }
            _ = add(JSONRow(id: id, depth: depth, key: key, value: "\"\(text)\""))
            return true
        default:
            let start = i
            while i < s.count, !",]} \n\r\t".unicodeScalars.contains(s[i]) { i += 1 }
            var word = String.UnicodeScalarView()
            word.append(contentsOf: s[start..<i])
            let literal = String(word)
            guard ["true", "false", "null"].contains(literal) || (Double(literal)?.isFinite == true && literal.first.map { $0 == "-" || $0.isNumber } == true) else { return false }
            _ = add(JSONRow(id: id, depth: depth, key: key, value: literal))
            return true
        }
    }
}
