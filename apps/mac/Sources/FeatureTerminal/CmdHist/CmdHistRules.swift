import Foundation
import OrreryBridge

public struct CmdHistEntry: Equatable, Identifiable, Sendable {
    public let cmd: String
    public let code: Int
    public let ms: UInt64
    public let at: UInt64
    public let raw: String

    public init(cmd: String, code: Int, ms: UInt64, at: UInt64, raw: String? = nil) {
        self.cmd = cmd
        self.code = code
        self.ms = ms
        self.at = at
        self.raw = raw ?? cmd
    }

    public var id: String { "\(at)|\(cmd)" }
    public var failed: Bool { code != 0 }
    public var date: Date { Date(timeIntervalSince1970: Double(at) / 1000) }
    public var summary: String { CmdHistRules.oneLine(cmd) }
}

public enum CmdHistRules {
    public static let maxRows = 200

    public static func project(_ cwd: String?) -> String? {
        guard let cwd, cwd.hasPrefix("/"), cwd.count <= 4096 else { return nil }
        return cwd
    }

    public static func insertion(_ cmd: String, bracketed: Bool) -> (text: String, firstLineOnly: Bool) {
        let unified = cmd.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
        let lines = unified.split(separator: "\n", omittingEmptySubsequences: false)
        let multi = lines.count > 1
        let body = (bracketed || !multi) ? unified : String(lines[0])
        return (stripControls(body), !bracketed && multi)
    }

    public static func runnable(_ cmd: String) -> String? {
        let unified = cmd.replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "\n")
        let line = unified.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !line.isEmpty, !line.contains("\n") else { return nil }
        let clean = stripControls(line).trimmingCharacters(in: .whitespaces)
        return clean.isEmpty ? nil : clean
    }

    static func stripControls(_ text: String) -> String {
        var out = String.UnicodeScalarView()
        for u in text.unicodeScalars {
            if u.value == 0x7f { continue }
            if u.value < 0x20 && u.value != 0x09 && u.value != 0x0a { continue }
            out.append(u)
        }
        return String(out)
    }

    public static func oneLine(_ cmd: String) -> String {
        cmd.split(whereSeparator: \.isNewline).map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }.joined(separator: " ")
    }

    public static func parse(_ reply: JSONValue, mask: (String) -> String) -> [CmdHistEntry] {
        guard case .array(let list) = reply else { return [] }
        var out: [CmdHistEntry] = []
        for v in list {
            guard let raw = v["cmd"]?.string, let at = v["at"]?.number, at >= 0 else { continue }
            let cmd = mask(raw).trimmingCharacters(in: .whitespacesAndNewlines)
            guard !cmd.isEmpty else { continue }
            out.append(CmdHistEntry(cmd: cmd, code: v["code"]?.int ?? 0, ms: UInt64(max(0, v["ms"]?.number ?? 0)), at: UInt64(at), raw: raw))
            if out.count >= maxRows { break }
        }
        return out
    }

    public static func filter(_ items: [CmdHistEntry], query: String) -> [CmdHistEntry] {
        let tokens = query.lowercased().split(whereSeparator: \.isWhitespace).map(String.init)
        guard !tokens.isEmpty else { return items }
        return items.filter { e in
            let hay = e.cmd.lowercased()
            return tokens.allSatisfy { hay.contains($0) }
        }
    }
}
