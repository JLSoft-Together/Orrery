import Foundation
import Observation
import OrreryBridge

public enum LaunchAgent: String, Sendable, CaseIterable, Identifiable {
    case claude, codex, shell

    public var id: String { rawValue }
    public var command: String? {
        switch self {
        case .claude: "claude"
        case .codex: "codex"
        case .shell: nil
        }
    }
    public var provider: Provider {
        switch self {
        case .claude: .claude
        case .codex: .codex
        case .shell: .shell
        }
    }
}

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
}

@MainActor
@Observable
public final class NewSessionModel {
    public static let agentPref = "ccm.mac.launch.agent.v1"

    public let machines: [LaunchMachine]
    public private(set) var machineId: String
    public var projectPath: String?
    public var agent: LaunchAgent {
        didSet { defaults.set(agent.rawValue, forKey: Self.agentPref) }
    }
    @ObservationIgnored private let defaults: UserDefaults

    public init(machines: [LaunchMachine], preferredProject: String? = nil, defaults: UserDefaults = .standard) {
        self.machines = machines
        self.defaults = defaults
        let first = machines.first { $0.info.isLocal } ?? machines.first { $0.selectable } ?? machines.first
        machineId = first?.id ?? MachineInfo.localId
        let projects = first?.projects ?? []
        projectPath = projects.first { $0.path == preferredProject }?.path ?? projects.first?.path
        agent = defaults.string(forKey: Self.agentPref).flatMap(LaunchAgent.init(rawValue:)) ?? .claude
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
        return LaunchRequest(machine: machineId, cwd: projectPath, agent: agent)
    }
}
