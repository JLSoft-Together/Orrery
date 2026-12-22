import Foundation

public struct PermRule: Sendable, Equatable {
    public var tool: String
    public var content: String?

    public var text: String {
        guard let content else { return tool }
        return "\(tool)(\(content))"
    }
}

public enum PermBreadth: Sendable, Equatable {
    case narrow, prefix, wide
}

public enum PermCoverage: String, Sendable, Equatable {
    case shared, local, denied
}

public struct PermAsk: Sendable, Equatable {
    public var at: String
    public var tool: String
    public var rules: [String]
    public var prefix: String?
}

public struct PermAdvice: Sendable, Equatable, Identifiable {
    public var id: String
    public var tool: String
    public var rule: String?
    public var count: Int
    public var lastAt: String
    public var risky: Bool
    public var covered: PermCoverage?

    public var tickable: Bool { rule != nil && !risky && covered == nil }
}

public struct PermRuleSet: Sendable, Equatable {
    public var state: String
    public var allow: [String]
    public var deny: [String]

    public init(state: String = "none", allow: [String] = [], deny: [String] = []) {
        self.state = state
        self.allow = allow
        self.deny = deny
    }
}

public enum PermRules {
    public static let maxPerWrite = 20
    static let shellTools: Set<String> = ["Bash", "PowerShell"]
    static let noBare: Set<String> = ["Bash", "PowerShell", "WebFetch"]
    static let riskyCommands: Set<String> = [
        "rm", "rmdir", "del", "sudo", "su", "doas", "chmod", "chown", "curl", "wget", "ssh", "scp", "sh", "bash", "zsh", "pwsh", "powershell",
        "cmd", "eval", "exec", "xargs", "env", "node", "python", "python3", "npx", "dd", "mkfs", "format", "kill", "pkill", "shutdown",
        "reboot", "Remove-Item", "Invoke-Expression", "iex",
    ]

    public static func parse(_ rule: String) -> PermRule? {
        let s = rule.trimmingCharacters(in: .whitespacesAndNewlines)
        guard let first = s.first, first.isASCII, first.isLetter else { return nil }
        let end = s.firstIndex { !($0.isASCII && ($0.isLetter || $0.isNumber || $0 == "_" || $0 == "-")) } ?? s.endIndex
        let tool = String(s[..<end])
        guard tool.count <= 128 else { return nil }
        let rest = s[end...]
        if rest.isEmpty { return PermRule(tool: tool, content: nil) }
        guard rest.first == "(", rest.last == ")", rest.count >= 3 else { return nil }
        let inner = String(rest.dropFirst().dropLast())
        guard inner.utf16.count <= 200, !inner.contains(where: { "()\r\n".contains($0) }) else { return nil }
        return PermRule(tool: tool, content: inner.trimmingCharacters(in: .whitespaces))
    }

    public static func isRisky(_ rule: String) -> Bool {
        guard let r = parse(rule) else { return true }
        if let c = r.content, c.allSatisfy({ $0 == "*" || $0 == ":" || $0.isWhitespace }) { return true }
        guard shellTools.contains(r.tool) else { return ["**", "/**", "//**"].contains(r.content ?? "") }
        guard let c = r.content else { return true }
        if c.contains(where: { ";&|`$<>\n\\\"'".contains($0) }) { return true }
        let first = String(c.prefix { !$0.isWhitespace && $0 != ":" })
        if riskyCommands.contains(first) || riskyCommands.contains(first.lowercased()) { return true }
        return c.range(of: #"^git\s+(?:push|reset|clean|rebase|filter-branch|checkout\s+--|restore|branch\s+-D)\b"#, options: .regularExpression) != nil
    }

    public static func breadth(_ rule: String) -> PermBreadth {
        guard let r = parse(rule) else { return .wide }
        guard let c = r.content, !c.isEmpty else { return .wide }
        if c.allSatisfy({ "*:/ ".contains($0) }) { return .wide }
        return c.hasSuffix("*") ? .prefix : .narrow
    }

    public static func suggest(_ ask: PermAsk) -> String? {
        if let r = ask.rules.first, !r.isEmpty { return r }
        if shellTools.contains(ask.tool) {
            guard let p = ask.prefix, !p.isEmpty else { return nil }
            return "\(ask.tool)(\(p):*)"
        }
        if noBare.contains(ask.tool) || parse(ask.tool) == nil { return nil }
        return ask.tool
    }

    static func starHead(_ c: String) -> String? {
        if c.hasSuffix(":*") { return String(c.dropLast(2)) }
        guard c.hasSuffix("*") else { return nil }
        let head = c.dropLast()
        guard head.last?.isWhitespace == true else { return nil }
        return String(head)
    }

    static func covered(_ rule: String, by allow: [String]) -> Bool {
        guard let r = parse(rule) else { return false }
        for entry in allow {
            guard let e = parse(entry), e.tool == r.tool else { continue }
            if e.content == nil || e.content == r.content { return true }
            guard shellTools.contains(r.tool), let ec = e.content, let rc = r.content, !rc.isEmpty, let head = starHead(ec) else { continue }
            let prefix = head.trimmingCharacters(in: .whitespaces)
            let mine = (starHead(rc) ?? rc).trimmingCharacters(in: .whitespaces)
            if !prefix.isEmpty, mine == prefix || mine.hasPrefix(prefix + " ") { return true }
        }
        return false
    }

    public static func advise(_ asks: [PermAsk], shared: PermRuleSet, local: PermRuleSet) -> [PermAdvice] {
        var out: [PermAdvice] = []
        for ask in asks {
            let rule = suggest(ask)
            let key = rule ?? "tool:\(ask.tool)"
            if let i = out.firstIndex(where: { $0.id == key }) {
                out[i].count += 1
                out[i].lastAt = max(out[i].lastAt, ask.at)
                continue
            }
            var coverage: PermCoverage?
            if let rule {
                if shared.deny.contains(rule) || local.deny.contains(rule) {
                    coverage = .denied
                } else if covered(rule, by: shared.allow) {
                    coverage = .shared
                } else if covered(rule, by: local.allow) {
                    coverage = .local
                }
            }
            out.append(PermAdvice(id: key, tool: ask.tool, rule: rule, count: 1, lastAt: ask.at, risky: rule.map(isRisky) ?? false, covered: coverage))
        }
        return out.sorted { $0.count != $1.count ? $0.count > $1.count : $0.lastAt > $1.lastAt }
    }
}
