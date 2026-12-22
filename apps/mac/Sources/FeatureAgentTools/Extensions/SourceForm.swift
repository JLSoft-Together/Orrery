import Foundation
import OrreryBridge

public enum SourceKind: String, Sendable, CaseIterable {
    case marketplace, mcp, plugin
}

public struct SourceForm: Sendable, Equatable {
    public var kind = SourceKind.marketplace
    public var repo = ""
    public var name = ""
    public var url = ""
    public var header = ""
    public var plugin = ""

    public init() {}

    private func clean(_ v: String) -> String { v.trimmingCharacters(in: .whitespacesAndNewlines) }

    public var invalid: String? {
        switch kind {
        case .marketplace:
            return InputRules.repo(clean(repo)) ? nil : "repo"
        case .plugin:
            return InputRules.pluginId(clean(plugin)) ? nil : "plugin"
        case .mcp:
            if !InputRules.full(clean(name), #"^[A-Za-z0-9][A-Za-z0-9_-]{0,39}$"#) { return "name" }
            if !InputRules.url(clean(url)) { return "url" }
            return InputRules.header(clean(header)) ? nil : "header"
        }
    }

    public func request(scope: String, dir: String) -> JSONValue? {
        guard invalid == nil else { return nil }
        switch kind {
        case .marketplace:
            return .object(["type": .string("marketplace"), "repo": .string(clean(repo))])
        case .plugin:
            return .object(["type": .string("plugin"), "ids": .array([.string(clean(plugin))]), "scope": .string(scope), "dir": .string(dir)])
        case .mcp:
            var req: [String: JSONValue] = ["type": .string("mcp"), "name": .string(clean(name)), "url": .string(clean(url)), "scope": .string(scope), "dir": .string(dir)]
            if !clean(header).isEmpty { req["header"] = .string(clean(header)) }
            return .object(req)
        }
    }

    public var secrets: [String] {
        let h = clean(header)
        guard kind == .mcp, !h.isEmpty else { return [] }
        let value = h.split(separator: ":", maxSplits: 1).last.map { clean(String($0)) } ?? ""
        return [h, value] + value.split(separator: " ").map(String.init).filter { $0.count >= 8 }
    }
}

public enum InputRules {
    public static func full(_ text: String, _ pattern: String) -> Bool {
        guard let re = try? NSRegularExpression(pattern: pattern) else { return false }
        let all = NSRange(text.startIndex..., in: text)
        return re.firstMatch(in: text, range: all)?.range == all
    }

    static func repo(_ v: String) -> Bool {
        full(v, #"^[A-Za-z0-9][A-Za-z0-9-]{0,38}/[A-Za-z0-9._-]{1,100}$"#)
    }

    static func pluginId(_ v: String) -> Bool {
        full(v, #"^[A-Za-z0-9][A-Za-z0-9._-]{0,99}@[A-Za-z0-9][A-Za-z0-9._-]{0,99}$"#)
    }

    static func url(_ v: String) -> Bool {
        guard v.utf16.count <= 2048, !v.unicodeScalars.contains(where: { $0.value <= 0x20 || $0.value == 0x7f }), let u = URLComponents(string: v) else { return false }
        return ["https", "http"].contains(u.scheme?.lowercased() ?? "") && !(u.host ?? "").isEmpty && u.user == nil && u.password == nil
    }

    static func header(_ v: String) -> Bool {
        v.isEmpty || full(v, #"^[A-Za-z0-9-]{1,64}:[ \t]*[^\x00-\x1f"\\]{1,2048}$"#)
    }
}

public struct OfferedPlugin: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var note: String
}

public struct PluginOffers: Sendable, Equatable {
    public var marketplace: String
    public var plugins: [OfferedPlugin]

    static func parse(_ v: JSONValue) -> PluginOffers {
        let rows = (v["plugins"]?.array ?? []).prefix(300).compactMap { p -> OfferedPlugin? in
            guard let id = p["id"]?.string, InputRules.pluginId(id) else { return nil }
            return OfferedPlugin(id: id, name: p["name"]?.string ?? id, note: p["description"]?.string ?? "")
        }
        return PluginOffers(marketplace: v["marketplace"]?.string ?? "", plugins: rows)
    }
}
