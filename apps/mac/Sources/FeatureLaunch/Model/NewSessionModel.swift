import Foundation
import Observation
import OrreryBridge

public struct LaunchProject: Sendable, Hashable, Identifiable {
    public var path: String
    public var name: String
    public var id: String { path }

    public init(path: String, name: String) {
        self.path = path
        self.name = name
    }
}

public struct LaunchMachine: Sendable, Equatable, Identifiable {
    public var info: MachineInfo
    public var sessionCount: Int
    public var projects: [LaunchProject]
    public var id: String { info.id }

    public init(info: MachineInfo, sessionCount: Int, projects: [LaunchProject]) {
        self.info = info
        self.sessionCount = sessionCount
        self.projects = projects
    }

    public var selectable: Bool { info.canOpenPane }
}

public enum LaunchBlock: String, Sendable, Equatable {
    case offline, role, remote
}

public struct LaunchRequest: Sendable, Equatable {
    public var machine: String
    public var cwd: String?
    public var agent: LaunchAgent
    public var model: LaunchModel?

    public init(machine: String, cwd: String?, agent: LaunchAgent, model: LaunchModel? = nil) {
        self.machine = machine
        self.cwd = cwd
        self.agent = agent
        self.model = model
    }

    public var command: String? { agent.command(model: model) }
}

@MainActor
@Observable
public final class NewSessionModel {
    public static let agentPref = Prefs.launchAgent

    public let machines: [LaunchMachine]
    public private(set) var machineId: String
    public var projectPath: String?
    public var agent: LaunchAgent {
        didSet {
            defaults.set(agent.rawValue, forKey: Self.agentPref)
            model = Self.savedModel(agent, defaults)
        }
    }
    public var model: LaunchModel? {
        didSet {
            if let model { defaults.set(model.id, forKey: Prefs.launchModel(agent)) }
        }
    }
    @ObservationIgnored private let defaults: UserDefaults

    public init(machines: [LaunchMachine], preferredProject: String? = nil, defaults: UserDefaults = .standard) {
        self.machines = machines
        self.defaults = defaults
        let first = machines.first { $0.info.isLocal } ?? machines.first { $0.selectable } ?? machines.first
        machineId = first?.id ?? MachineInfo.localId
        let projects = first?.projects ?? []
        projectPath = projects.first { $0.path == preferredProject }?.path ?? projects.first?.path
        let agent = defaults.string(forKey: Self.agentPref).flatMap(LaunchAgent.init(rawValue:)) ?? .claude
        self.agent = agent
        model = Self.savedModel(agent, defaults)
    }

    static func savedModel(_ agent: LaunchAgent, _ defaults: UserDefaults) -> LaunchModel? {
        let models = agent.models
        guard let first = models.first else { return nil }
        let saved = defaults.string(forKey: Prefs.launchModel(agent))
        return models.first { $0.id == saved } ?? first
    }

    public var models: [LaunchModel] { agent.models }

    public func cycleModel() {
        let list = models
        guard !list.isEmpty else { return }
        let i = model.flatMap { list.firstIndex(of: $0) } ?? -1
        model = list[(i + 1) % list.count]
    }

    public var machine: LaunchMachine? { machines.first { $0.id == machineId } }
    public var projects: [LaunchProject] { machine?.projects ?? [] }
    public var project: LaunchProject? { projects.first { $0.path == projectPath } }

    public func select(machine id: String) {
        guard id != machineId, let m = machines.first(where: { $0.id == id }), m.selectable else { return }
        machineId = id
        projectPath = m.projects.first?.path
    }

    public func block(for m: LaunchMachine) -> LaunchBlock? {
        if m.info.isLocal { return nil }
        if m.info.reach != .online { return .offline }
        if !(m.info.role?.canOpenPane ?? false) { return .role }
        return .remote
    }

    public var block: LaunchBlock? { machine.flatMap { block(for: $0) } }

    public var canCreate: Bool { machine != nil && block == nil }

    public func request() -> LaunchRequest? {
        guard canCreate else { return nil }
        return LaunchRequest(machine: machineId, cwd: projectPath, agent: agent, model: model)
    }
}
