import Foundation
import OrreryBridge

public struct ProjectDefault: Codable, Equatable, Sendable {
    public var path: String
    public var agent: String
    public var model: String?
    public var template: String?

    public init(path: String, agent: String, model: String? = nil, template: String? = nil) {
        self.path = path
        self.agent = agent
        self.model = model
        self.template = template
    }
}

public enum LaunchProjectDefaults {
    public static let max = 60
    public static let key = "ccm.mac.launch.projectDefaults.v1"

    public static func load(_ defaults: UserDefaults) -> [ProjectDefault] {
        guard let data = defaults.string(forKey: key)?.data(using: .utf8), let list = try? JSONDecoder().decode([ProjectDefault].self, from: data) else { return [] }
        return clean(list)
    }

    public static func clean(_ list: [ProjectDefault]) -> [ProjectDefault] {
        var seen = Set<String>()
        var out: [ProjectDefault] = []
        for d in list where !d.path.isEmpty && LaunchAgent(rawValue: d.agent) != nil && seen.insert(d.path).inserted {
            out.append(ProjectDefault(path: d.path, agent: d.agent, model: d.model.flatMap { LaunchTemplates.isModelId($0) ? $0 : nil }, template: d.template))
            if out.count >= max { break }
        }
        return out
    }

    public static func touch(_ list: [ProjectDefault], _ entry: ProjectDefault) -> [ProjectDefault] {
        clean([entry] + list.filter { $0.path != entry.path })
    }

    public static func find(_ path: String?, in defaults: UserDefaults) -> ProjectDefault? {
        guard let path else { return nil }
        return load(defaults).first { $0.path == path }
    }

    public static func record(_ request: LaunchRequest, defaults: UserDefaults) {
        guard let project = request.project, request.resume == nil else { return }
        let entry = ProjectDefault(path: project, agent: request.agent.rawValue, model: request.model?.cliName, template: request.template?.id)
        let enc = JSONEncoder()
        enc.outputFormatting = [.sortedKeys]
        guard let data = try? enc.encode(touch(load(defaults), entry)), let text = String(data: data, encoding: .utf8) else { return }
        defaults.set(text, forKey: key)
    }
}
