import Foundation
import OrreryBridge

public struct McpField: Sendable, Equatable, Identifiable {
    public var key: String
    public var secret = false
    public var required = false
    public var pattern: String
    public var fallback = ""

    public var id: String { key }
}

public struct McpEntry: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var vendor: String
    public var server: String
    public var source: String
    public var match: [String] = []
    public var prereqs: [String] = []
    public var scopes = ["user", "project", "local"]
    public var fields: [McpField] = []

    private static let token = #"^[A-Za-z0-9_.\-]{8,512}$"#

    public static let all: [McpEntry] = [
        McpEntry(id: "orrery", name: "Orrery", vendor: "Orrery", server: "orrery", source: "${ORRERY_API:-http://127.0.0.1:9}/mcp", scopes: ["user"]),
        McpEntry(id: "figma", name: "Figma", vendor: "Figma", server: "figma", source: "https://mcp.figma.com/mcp", match: ["plugin:figma:figma", "figma-desktop"]),
        McpEntry(id: "github", name: "GitHub", vendor: "GitHub", server: "github", source: "https://api.githubcopilot.com/mcp/", match: ["plugin:github:github"], fields: [
            McpField(key: "GITHUB_PAT", secret: true, required: true, pattern: token),
        ]),
        McpEntry(id: "gitlab", name: "GitLab", vendor: "GitLab", server: "gitlab", source: "https://{GITLAB_HOST}/api/v4/mcp", match: ["GitLab", "plugin:gitlab:gitlab"], fields: [
            McpField(key: "GITLAB_HOST", required: true, pattern: #"^[A-Za-z0-9.-]{1,253}(:[0-9]{1,5})?$"#, fallback: "gitlab.com"),
        ]),
        McpEntry(id: "discord", name: "Discord", vendor: "SaseQ/discord-mcp", server: "discord", source: "docker run --rm -i saseq/discord-mcp:latest", match: ["discord-mcp"], prereqs: ["docker"], fields: [
            McpField(key: "DISCORD_TOKEN", secret: true, required: true, pattern: token),
            McpField(key: "DISCORD_GUILD_ID", pattern: #"^[0-9]{5,25}$"#),
        ]),
        McpEntry(id: "meshy", name: "Meshy AI", vendor: "Meshy", server: "meshy", source: "npx -y @meshy-ai/meshy-mcp-server", match: ["meshy-ai"], prereqs: ["node"], fields: [
            McpField(key: "MESHY_API_KEY", secret: true, required: true, pattern: token),
        ]),
        McpEntry(id: "blender", name: "Blender", vendor: "ahujasid/blender-mcp", server: "blender", source: "uvx mcp-for-blender", match: ["blender-mcp"], prereqs: ["uv"]),
        McpEntry(id: "godot", name: "Godot", vendor: "Coding-Solo/godot-mcp", server: "godot", source: "npx -y @coding-solo/godot-mcp", match: ["godot-mcp"], prereqs: ["node"], fields: [
            McpField(key: "GODOT_PATH", pattern: #"^(?:[A-Za-z]:[\\/]|/)[^"<>|?*\x00-\x1f]{1,500}$"#),
        ]),
    ]

    public func installed(_ servers: [McpServer]) -> Bool {
        servers.contains { $0.name == server || match.contains($0.name) }
    }

    public func cleaned(_ values: [String: String]) -> [String: String] {
        var out: [String: String] = [:]
        for f in fields {
            let v = (values[f.key] ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
            if !v.isEmpty { out[f.key] = v }
        }
        return out
    }

    public func invalidField(_ values: [String: String]) -> String? {
        let clean = cleaned(values)
        return fields.first { f in
            guard let v = clean[f.key] else { return f.required && f.fallback.isEmpty }
            return !InputRules.full(v, f.pattern)
        }?.key
    }
}
