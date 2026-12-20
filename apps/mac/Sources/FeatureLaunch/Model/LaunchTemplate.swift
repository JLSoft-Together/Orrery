import Foundation
import Observation
import OrreryBridge

public struct LaunchTemplate: Codable, Equatable, Identifiable, Sendable {
    public var id: String
    public var name: String
    public var agent: String
    public var model: String?
    public var permissionMode: String?
    public var effort: String?
    public var prompt: String?

    public init(id: String, name: String, agent: String, model: String? = nil, permissionMode: String? = nil, effort: String? = nil, prompt: String? = nil) {
        self.id = id
        self.name = name
        self.agent = agent
        self.model = model
        self.permissionMode = permissionMode
        self.effort = effort
        self.prompt = prompt
    }

    public var launchAgent: LaunchAgent? { LaunchAgent(rawValue: agent) }

    public var command: String? {
        guard let base = launchAgent?.command else { return nil }
        let codex = agent == "codex"
        var parts = [base]
        if let model { parts += [codex ? "-m" : "--model", model] }
        if let permissionMode { parts += [codex ? "-s" : "--permission-mode", permissionMode] }
        if let effort { parts += ["--effort", effort] }
        return parts.joined(separator: " ")
    }

    public var preview: String { command ?? agent }
}

public enum LaunchTemplates {
    public static let max = 12
    public static let nameMax = 30
    public static let promptMax = 2000
    public static let key = "ccm.mac.launch.templates.v1"

    static let claudePermissions = ["plan", "acceptEdits", "auto", "manual", "dontAsk"]
    static let codexPermissions = ["read-only", "workspace-write"]
    static let claudeEfforts = ["low", "medium", "high", "xhigh", "max"]

    public static func isTemplateAgent(_ v: String) -> Bool { v == "claude" || v == "codex" }

    public static func permissions(_ agent: String) -> [String] { agent == "claude" ? claudePermissions : codexPermissions }

    public static func efforts(_ agent: String) -> [String] { agent == "claude" ? claudeEfforts : [] }

    public static func isModelId(_ v: String) -> Bool {
        func alnum(_ s: Unicode.Scalar) -> Bool { s.isASCII && CharacterSet.alphanumerics.contains(s) }
        guard let first = v.unicodeScalars.first, alnum(first), v.utf8.count <= 64 else { return false }
        return v.unicodeScalars.allSatisfy { alnum($0) || $0 == "." || $0 == "_" || $0 == "-" }
    }

    public static func clean(_ t: LaunchTemplate) -> LaunchTemplate? {
        guard isTemplateAgent(t.agent), !t.id.isEmpty else { return nil }
        let name = String(t.name.trimmingCharacters(in: .whitespacesAndNewlines).prefix(nameMax))
        guard !name.isEmpty else { return nil }
        let prompt = t.prompt.flatMap { $0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? nil : String($0.prefix(promptMax)) }
        return LaunchTemplate(
            id: t.id, name: name, agent: t.agent, model: t.model.flatMap { isModelId($0) ? $0 : nil },
            permissionMode: t.permissionMode.flatMap { permissions(t.agent).contains($0) ? $0 : nil },
            effort: t.effort.flatMap { efforts(t.agent).contains($0) ? $0 : nil }, prompt: prompt
        )
    }

    public static func clean(_ list: [LaunchTemplate]) -> [LaunchTemplate] {
        var out: [LaunchTemplate] = []
        for t in list {
            guard let c = clean(t), !out.contains(where: { $0.id == c.id }) else { continue }
            out.append(c)
            if out.count >= max { break }
        }
        return out
    }

    public static func decode(_ json: String?) -> [LaunchTemplate] {
        guard let data = json?.data(using: .utf8), let raw = try? JSONSerialization.jsonObject(with: data) as? [Any] else { return [] }
        let items = raw.compactMap { item -> LaunchTemplate? in
            guard let d = try? JSONSerialization.data(withJSONObject: item) else { return nil }
            return try? JSONDecoder().decode(LaunchTemplate.self, from: d)
        }
        return clean(items)
    }

    public static func encode(_ list: [LaunchTemplate]) -> String {
        let enc = JSONEncoder()
        enc.outputFormatting = [.sortedKeys]
        return (try? enc.encode(clean(list))).flatMap { String(data: $0, encoding: .utf8) } ?? "[]"
    }
}

@MainActor
@Observable
public final class LaunchTemplateStore {
    public private(set) var list: [LaunchTemplate]
    @ObservationIgnored private let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        list = LaunchTemplates.decode(defaults.string(forKey: LaunchTemplates.key))
    }

    public func templates(for agent: LaunchAgent) -> [LaunchTemplate] { list.filter { $0.agent == agent.rawValue } }

    public var isFull: Bool { list.count >= LaunchTemplates.max }

    @discardableResult
    public func save(_ t: LaunchTemplate) -> Bool {
        guard let c = LaunchTemplates.clean(t) else { return false }
        if let i = list.firstIndex(where: { $0.id == c.id }) {
            list[i] = c
        } else {
            guard !isFull else { return false }
            list.append(c)
        }
        persist()
        return true
    }

    public func delete(_ id: String) {
        list.removeAll { $0.id == id }
        persist()
    }

    private func persist() { defaults.set(LaunchTemplates.encode(list), forKey: LaunchTemplates.key) }
}

public struct LaunchTemplateDraft: Equatable {
    public var id: String
    public var name = ""
    public var agent: String
    public var model: String?
    public var permissionMode: String?
    public var effort: String?
    public var prompt = ""

    public init(agent: LaunchAgent) {
        id = UUID().uuidString
        self.agent = agent.rawValue
    }

    public init(_ t: LaunchTemplate) {
        id = t.id
        name = t.name
        agent = t.agent
        model = t.model
        permissionMode = t.permissionMode
        effort = t.effort
        prompt = t.prompt ?? ""
    }

    public var template: LaunchTemplate {
        LaunchTemplate(id: id, name: name, agent: agent, model: model, permissionMode: permissionMode, effort: effort, prompt: prompt)
    }

    public var isValid: Bool { LaunchTemplates.clean(template) != nil }

    public var permissionOptions: [String] { LaunchTemplates.permissions(agent) }
    public var effortOptions: [String] { LaunchTemplates.efforts(agent) }
}
