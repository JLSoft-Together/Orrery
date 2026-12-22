import Foundation
import OrreryBridge

public enum SecretMask {
    public static let hidden = "********"
    private static let words = ["key", "token", "secret", "pass", "auth", "credential"]
    private static let prefixes = ["sk_", "sk-", "ghp_", "gho_", "github_pat_", "akia", "aiza", "xox", "eyj"]

    static func secretName(_ name: String) -> Bool {
        let low = name.lowercased()
        return words.contains { low.contains($0) }
    }

    static func tokens(_ text: String) -> [String] {
        var out: [String] = []
        var cur = ""
        var quote: Character?
        for c in text {
            if let q = quote {
                if c == q { quote = nil }
            } else if c == "\"" || c == "'" {
                quote = c
            } else if c.isWhitespace {
                if !cur.isEmpty { out.append(cur) }
                cur = ""
                continue
            }
            cur.append(c)
        }
        if !cur.isEmpty { out.append(cur) }
        return out
    }

    private static func assignment(_ token: String) -> Bool {
        let name = token.prefix { $0 != "=" }.drop { $0 == "\"" || $0 == "'" }
        return !name.isEmpty && name.allSatisfy { ($0.isASCII && ($0.isUppercase || $0.isNumber)) || $0 == "_" }
    }

    private static func looksSecret(_ token: String) -> Bool {
        let bare = token.trimmingCharacters(in: CharacterSet(charactersIn: "\"'")).lowercased()
        if prefixes.contains(where: { bare.hasPrefix($0) }) { return true }
        guard let scheme = bare.range(of: "://") else { return false }
        return bare[scheme.upperBound...].prefix { $0 != "/" }.contains("@")
    }

    private static func hideValue(_ token: String, afterDefine: Bool) -> String? {
        guard let eq = token.firstIndex(of: "=") else { return nil }
        let head = String(token[..<eq])
        if head == "--dart-define" {
            let rest = token[token.index(after: eq)...]
            guard let second = rest.firstIndex(of: "=") else { return "\(head)=\(hidden)" }
            return "\(token[..<second])=\(hidden)"
        }
        if head.hasPrefix("-P") || head.hasPrefix("-D") || afterDefine || assignment(token) || secretName(head) { return "\(head)=\(hidden)" }
        return nil
    }

    public static func command(_ text: String) -> String {
        var out: [String] = []
        var previous = ""
        for token in tokens(text) {
            let afterDefine = previous == "--dart-define"
            let afterSecret = previous.hasPrefix("-") && !previous.contains("=") && secretName(previous)
            let shown = if afterSecret && !token.hasPrefix("-") { hidden }
            else if let h = hideValue(token, afterDefine: afterDefine) { h }
            else if looksSecret(token) { hidden }
            else { token }
            previous = token
            out.append(shown)
        }
        return out.joined(separator: " ")
    }
}

public enum ConfigKind: String, CaseIterable, Sendable {
    case flutter, android, custom

    public var fields: [String] {
        switch self {
        case .flutter: ["name", "entrypoint", "device", "mode", "flavor", "args", "attachArgs"]
        case .android: ["name", "module", "variant", "device", "args"]
        case .custom: ["name", "command"]
        }
    }
}

public struct RunConfigDraft: Equatable, Sendable, CustomStringConvertible, CustomReflectable {
    public private(set) var raw: [String: JSONValue]

    public init(_ value: JSONValue) {
        raw = value.object ?? [:]
    }

    public static func blank(_ kind: ConfigKind, root: String, name: String) -> RunConfigDraft {
        var o: [String: JSONValue] = [
            "name": .string(name), "type": .string(kind.rawValue), "cwd": .string(root), "shared": .bool(false), "env": .object([:]), "beforeLaunch": .array([]),
        ]
        switch kind {
        case .flutter:
            o.merge(["entrypoint": .string("lib/main.dart"), "device": .string("selected"), "mode": .string("debug"), "flavor": .string(""), "args": .string(""), "attachArgs": .string("")]) { $1 }
        case .android:
            o.merge(["module": .string(":app"), "variant": .string("debug"), "device": .string("selected"), "args": .string("")]) { $1 }
        case .custom:
            o["command"] = .string("")
        }
        return RunConfigDraft(.object(o))
    }

    public var id: String? { raw["id"]?.string }
    public var name: String { raw["name"]?.string ?? "" }
    public var kind: ConfigKind { raw["type"]?.string.flatMap(ConfigKind.init) ?? .custom }
    public var shared: Bool { raw["shared"]?.bool == true }
    public var json: JSONValue { .object(raw) }

    public subscript(field: String) -> String {
        get { raw[field]?.string ?? "" }
        set { raw[field] = .string(newValue) }
    }

    public var envKeys: [String] { (raw["env"]?.object ?? [:]).keys.sorted() }

    public func envValue(_ key: String) -> String { raw["env"]?.object?[key]?.string ?? "" }

    public func envShown(_ key: String, revealed: Bool) -> String {
        let v = envValue(key)
        return v.isEmpty || revealed ? v : SecretMask.hidden
    }

    public static func validEnvKey(_ key: String) -> Bool {
        guard let first = key.first, !(first.isASCII && first.isNumber) else { return false }
        return key.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "_") }
    }

    public mutating func setEnv(_ key: String, _ value: String) {
        var env = raw["env"]?.object ?? [:]
        env[key] = .string(value)
        raw["env"] = .object(env)
    }

    public mutating func removeEnv(_ key: String) {
        var env = raw["env"]?.object ?? [:]
        env[key] = nil
        raw["env"] = .object(env)
    }

    public var cleaned: RunConfigDraft {
        var next = self
        for f in kind.fields where next.raw[f] != nil { next[f] = next[f].trimmingCharacters(in: .whitespacesAndNewlines) }
        return next
    }

    public var invalidField: String? {
        let c = cleaned
        if c.name.isEmpty { return "name" }
        if kind == .custom && c["command"].isEmpty { return "command" }
        if kind == .flutter && !["debug", "profile", "release"].contains(c["mode"]) { return "mode" }
        if kind == .flutter && c["entrypoint"].isEmpty { return "entrypoint" }
        if kind == .android && !c["module"].hasPrefix(":") { return "module" }
        return nil
    }

    public var summary: String {
        var parts: [String] = []
        switch kind {
        case .flutter: parts = [self["entrypoint"], self["mode"], self["flavor"], SecretMask.command(self["args"]), SecretMask.command(self["attachArgs"])]
        case .android: parts = [self["module"], self["variant"], SecretMask.command(self["args"])]
        case .custom: parts = [SecretMask.command(self["command"])]
        }
        parts += envKeys.map { "\($0)=\(SecretMask.hidden)" }
        parts += (raw["beforeLaunch"]?.array ?? []).compactMap(\.string).map(SecretMask.command)
        return parts.filter { !$0.isEmpty }.joined(separator: " | ")
    }

    public var description: String { "RunConfigDraft(\(name), \(kind.rawValue), env: \(envKeys.count))" }

    public var customMirror: Mirror { Mirror(self, children: ["name": name, "kind": kind.rawValue]) }
}

public struct ImportCandidate: Equatable, Sendable, Identifiable {
    public var draft: RunConfigDraft
    public var imported: Bool
    public var clash: Bool
    public var id: String { draft.id ?? draft.name }

    public static func classify(found: [RunConfigDraft], have: [RunConfigDraft]) -> [ImportCandidate] {
        var out: [ImportCandidate] = []
        for c in found {
            if out.contains(where: { $0.draft.id == c.id }) { continue }
            let imported = have.contains { $0.id == c.id }
            let clash = !imported && (have.contains { $0.name == c.name } || found.contains { $0.id != c.id && $0.name == c.name })
            out.append(ImportCandidate(draft: c, imported: imported, clash: clash))
        }
        return out
    }
}
