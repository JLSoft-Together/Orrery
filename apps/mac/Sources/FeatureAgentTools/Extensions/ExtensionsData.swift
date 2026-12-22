import Foundation
import OrreryBridge

public struct CatalogEntry: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var vendor: String
    public var repo: String
    public var marketplace: String
    public var plugins: [String]

    public static let all: [CatalogEntry] = [
        CatalogEntry(id: "pm-skills", name: "PM Skills", vendor: "phuryn", repo: "phuryn/pm-skills", marketplace: "pm-skills", plugins: [
            "pm-product-discovery", "pm-product-strategy", "pm-execution", "pm-market-research", "pm-data-analytics", "pm-go-to-market",
            "pm-marketing-growth", "pm-toolkit", "pm-ai-shipping",
        ]),
        CatalogEntry(id: "ui-ux-pro-max", name: "UI/UX Pro Max", vendor: "nextlevelbuilder", repo: "nextlevelbuilder/ui-ux-pro-max-skill", marketplace: "ui-ux-pro-max-skill", plugins: ["ui-ux-pro-max"]),
        CatalogEntry(id: "frontend-design", name: "Frontend Design", vendor: "Anthropic", repo: "anthropics/claude-plugins-official", marketplace: "claude-plugins-official", plugins: ["frontend-design"]),
        CatalogEntry(id: "unity-plugin", name: "Unity Agent", vendor: "Unity Technologies", repo: "anthropics/claude-plugins-official", marketplace: "claude-plugins-official", plugins: ["unity"]),
    ]

    public func installed(_ have: [InstalledPlugin]) -> Bool {
        plugins.allSatisfy { p in have.contains { $0.id.prefix { $0 != "@" } == p[...] } }
    }

    public func commands(scope: String, known: [String]) -> [String] {
        var out: [String] = known.contains(marketplace) ? [] : ["claude plugin marketplace add \(repo)"]
        out += plugins.map { "claude plugin install \($0)@\(marketplace) -s \(scope)" }
        return out
    }
}

public struct InstalledPlugin: Sendable, Equatable, Identifiable {
    public var name: String
    public var scope: String
    public var enabled: Bool

    public var id: String { name }
    public var key: String { "\(name)|\(scope)" }
}

public struct ExtStatus: Sendable, Equatable {
    public var cli: Bool
    public var node: Bool
    public var uv: Bool
    public var docker: Bool
    public var plugins: [InstalledPlugin]
    public var marketplaces: [String]
    public var userSkills: Int
    public var projectSkills: Int

    static func parse(_ v: JSONValue) -> ExtStatus {
        ExtStatus(
            cli: v["cli"]?.bool == true,
            node: v["prereqs"]?["node"]?.bool == true,
            uv: v["prereqs"]?["uv"]?.bool == true,
            docker: v["prereqs"]?["docker"]?.bool == true,
            plugins: (v["plugins"]?.array ?? []).compactMap { p in
                guard let id = p["id"]?.string, !id.isEmpty else { return nil }
                return InstalledPlugin(name: id, scope: p["scope"]?.string ?? "user", enabled: p["enabled"]?.bool == true)
            },
            marketplaces: v["marketplaces"]?.texts ?? [],
            userSkills: v["skills"]?["user"]?.array?.count ?? 0,
            projectSkills: v["skills"]?["project"]?.array?.count ?? 0
        )
    }
}

public struct McpServer: Sendable, Equatable, Identifiable {
    public var name: String
    public var state: String
    public var scopes: [String]
    public var plugin: String?

    public var id: String { name }
    public var needsLogin: Bool { (state == "needsAuth" || state == "needs-auth") && Self.loginName(name) }
    public var removableScopes: [String] { plugin == nil ? scopes.filter { ["user", "project", "local"].contains($0) } : [] }

    static func loginName(_ name: String) -> Bool {
        guard let first = name.first, first.isASCII, first.isLetter || first.isNumber, name.count <= 100 else { return false }
        return name.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || "._:-".contains($0)) }
    }

    static func parse(_ v: JSONValue) -> [McpServer] {
        (v["servers"]?.array ?? []).compactMap { m in
            guard let name = m["name"]?.string, !name.isEmpty else { return nil }
            return McpServer(name: name, state: m["state"]?.string ?? "unknown", scopes: m["scopes"]?.texts ?? [], plugin: m["plugin"]?.string)
        }
    }
}

public struct HookRow: Sendable, Equatable, Identifiable {
    public var id: String
    public var event: String
    public var matcher: String?
    public var text: String
    public var source: String
    public var plugin: String?
    public var orrery: Bool
    public var enabled: Bool
    public var toggleable: Bool
    public var testable: Bool
}

public struct HookList: Sendable, Equatable {
    public var rows: [HookRow]
    public var disableAll: Bool
    public var unreadable: [String]

    static func parse(_ v: JSONValue) -> HookList {
        let rows = (v["rows"]?.array ?? []).prefix(200).compactMap { r -> HookRow? in
            guard let id = r["id"]?.string, !id.isEmpty else { return nil }
            return HookRow(
                id: id, event: r["event"]?.string ?? "", matcher: r["matcher"]?.string.flatMap { $0.isEmpty ? nil : $0 },
                text: String(AgentMask.mask(r["text"]?.string ?? "").prefix(400)), source: r["source"]?.string ?? "user", plugin: r["plugin"]?.string,
                orrery: r["orrery"]?.bool == true, enabled: r["enabled"]?.bool == true,
                toggleable: r["toggleable"]?.bool == true, testable: r["testable"]?.bool == true
            )
        }
        let unreadable = (v["files"]?.array ?? []).filter { $0["state"]?.string == "unreadable" }.compactMap { $0["source"]?.string }
        return HookList(rows: rows, disableAll: v["disableAll"]?.bool == true, unreadable: unreadable)
    }
}

public struct HookRun: Sendable, Equatable {
    public static let outputMax = 4000
    public var code: Int?
    public var timedOut: Bool
    public var ms: Int
    public var output: String
    public var truncated: Bool

    public var ok: Bool { !timedOut && code == 0 }

    static func parse(_ v: JSONValue) -> HookRun {
        let joined = [v["stdout"]?.string ?? "", v["stderr"]?.string ?? ""].filter { !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }.joined(separator: "\n")
        let masked = AgentMask.mask(joined)
        return HookRun(
            code: v["code"]?.int, timedOut: v["timedOut"]?.bool == true, ms: v["ms"]?.int ?? 0,
            output: String(masked.prefix(outputMax)), truncated: v["truncated"]?.bool == true || masked.count > outputMax
        )
    }
}
