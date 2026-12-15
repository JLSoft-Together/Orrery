import Foundation
import Observation
import OrreryBridge
import OrreryUI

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
    public var worktree = false {
        didSet { if worktree != oldValue { error = nil } }
    }
    public var worktreeName = "" {
        didSet { if worktreeName != oldValue { error = nil } }
    }
    public private(set) var creating = false
    public private(set) var error: String?
    @ObservationIgnored private let defaults: UserDefaults
    @ObservationIgnored private let git: any GitSource

    public init(machines: [LaunchMachine], preferredProject: String? = nil, defaults: UserDefaults = .standard, git: any GitSource = UnavailableGitSource()) {
        self.machines = machines
        self.defaults = defaults
        self.git = git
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

    public var canCreate: Bool {
        guard machine != nil, block == nil, !creating else { return false }
        return !worktree || worktreePath != nil
    }

    public var branchName: String { worktreeName.trimmingCharacters(in: .whitespaces) }

    public var worktreeProblem: String? {
        guard worktree else { return nil }
        if projectPath == nil { return "launch.worktree.noProject" }
        if branchName.isEmpty { return nil }
        return GitRefName.isValid(branchName) ? nil : "launch.worktree.invalid"
    }

    public var worktreePath: String? {
        guard worktree, machine?.info.isLocal ?? false, let repo = projectPath, GitRefName.isValid(branchName) else { return nil }
        return GitRefName.worktreePath(repo: repo, branch: branchName)
    }

    public func request() -> LaunchRequest? {
        guard canCreate, !worktree else { return nil }
        return LaunchRequest(machine: machineId, cwd: projectPath, agent: agent, model: model)
    }

    public func prepare() async -> LaunchRequest? {
        guard canCreate else { return nil }
        guard worktree else { return request() }
        guard let repo = projectPath, let path = worktreePath else { return nil }
        creating = true
        error = nil
        defer { creating = false }
        do {
            try await git.addWorktree(repo: repo, path: path, branch: branchName)
        } catch GitError.rejected(let s) {
            error = s
            return nil
        } catch {
            self.error = L.s(error as? GitError == .invalidName ? "launch.worktree.invalid" : "launch.worktree.failed")
            return nil
        }
        return LaunchRequest(machine: machineId, cwd: path, agent: agent, model: model)
    }
}
