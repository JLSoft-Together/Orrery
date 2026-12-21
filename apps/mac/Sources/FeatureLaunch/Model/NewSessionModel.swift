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
    public var template: LaunchTemplate?
    public var project: String?
    public var resume: LaunchResumeItem?

    public init(machine: String, cwd: String?, agent: LaunchAgent, model: LaunchModel? = nil, template: LaunchTemplate? = nil, project: String? = nil, resume: LaunchResumeItem? = nil) {
        self.resume = resume
        self.project = project
        self.machine = machine
        self.cwd = cwd
        self.agent = agent
        self.model = model
        self.template = template
    }

    public var command: String? {
        if let resume { return resume.command }
        guard let template else { return agent.command(model: model) }
        let sheetModel = model.flatMap { agent.models.contains($0) ? $0.cliName : nil }
        return template.command(fallbackModel: sheetModel)
    }
}

@MainActor
@Observable
public final class NewSessionModel {
    public static let agentPref = Prefs.launchAgent

    public let machines: [LaunchMachine]
    public private(set) var machineId: String
    public var projectPath: String? {
        didSet {
            if projectPath != oldValue {
                resumeExpanded = false
                applyProjectDefault()
            }
        }
    }
    public var resumeExpanded = false
    public var agent: LaunchAgent {
        didSet {
            if !applyingDefault { defaults.set(agent.rawValue, forKey: Self.agentPref) }
            model = Self.savedModel(agent, defaults)
            if let t = selectedTemplate, t.agent != agent.rawValue { selectedTemplateId = nil }
            account = nil
        }
    }
    public var selectedTemplateId: String?
    public var draft: LaunchTemplateDraft?
    public let templates: LaunchTemplateStore
    public private(set) var recentPaths: [String]
    public internal(set) var pinnedPaths: [String]
    public internal(set) var devUrl: String?
    public var urlField = false
    public var urlDraft = ""
    public internal(set) var urlInvalid = false
    @ObservationIgnored private let claudeLimits: PlanLimits?
    @ObservationIgnored private let codexLimits: PlanLimits?
    @ObservationIgnored private let now: Date
    public var model: LaunchModel? {
        didSet {
            if !applyingDefault, let model { defaults.set(model.id, forKey: Prefs.launchModel(agent)) }
        }
    }
    public var worktree = false {
        didSet { if worktree != oldValue { error = nil } }
    }
    public var worktreeName = "" {
        didSet { if worktreeName != oldValue { error = nil } }
    }
    public internal(set) var creating = false
    public internal(set) var error: String?
    public internal(set) var accounts = LaunchAccounts.empty
    public internal(set) var account: String?
    @ObservationIgnored let defaults: UserDefaults
    @ObservationIgnored private let git: any GitSource
    @ObservationIgnored let hooks: LaunchHooks
    @ObservationIgnored var applyingDefault = false
    @ObservationIgnored var resumeCache: (project: String, stamp: Int, list: LaunchResumeList)?
    public var resumeTimedOut = false

    public init(machines: [LaunchMachine], preferredProject: String? = nil, defaults: UserDefaults = .standard, git: any GitSource = UnavailableGitSource(), templates: LaunchTemplateStore? = nil, claudeLimits: PlanLimits? = nil, codexLimits: PlanLimits? = nil, now: Date = Date(), hooks: LaunchHooks = LaunchHooks()) {
        self.hooks = hooks
        self.machines = machines
        self.defaults = defaults
        self.git = git
        self.templates = templates ?? LaunchTemplateStore(defaults: defaults)
        self.claudeLimits = claudeLimits
        self.codexLimits = codexLimits
        self.now = now
        recentPaths = defaults.stringArray(forKey: LaunchRecent.key) ?? []
        pinnedPaths = defaults.stringArray(forKey: LaunchRecent.pinnedKey) ?? []
        devUrl = defaults.string(forKey: LaunchWebURL.devKey)
        let first = machines.first { $0.info.isLocal } ?? machines.first { $0.selectable } ?? machines.first
        machineId = first?.id ?? MachineInfo.localId
        let projects = first?.projects ?? []
        projectPath = projects.first { $0.path == preferredProject }?.path ?? projects.first?.path
        let agent = defaults.string(forKey: Self.agentPref).flatMap(LaunchAgent.init(rawValue:)) ?? .claude
        self.agent = agent
        model = Self.savedModel(agent, defaults)
        applyProjectDefault()
    }

    static func savedModel(_ agent: LaunchAgent, _ defaults: UserDefaults) -> LaunchModel? {
        let models = agent.models
        guard let first = models.first else { return nil }
        let saved = defaults.string(forKey: Prefs.launchModel(agent))
        return models.first { $0.id == saved } ?? first
    }

    public var models: [LaunchModel] { agent.models }

    public var agentTemplates: [LaunchTemplate] { templates.templates(for: agent) }
    public var selectedTemplate: LaunchTemplate? { templates.list.first { $0.id == selectedTemplateId } }
    public var soon: LaunchSoon? { LaunchLimits.soon(agent: agent, claude: claudeLimits, codex: codexLimits, now: now) }

    public var recent: [LaunchProject] {
        let known = projects
        return LaunchRecent.ordered(pinned: pinnedPaths, recent: recentPaths, known: known.map(\.path)).compactMap { p in known.first { $0.path == p } }
    }

    public func toggleTemplate(_ t: LaunchTemplate) {
        selectedTemplateId = selectedTemplateId == t.id ? nil : t.id
    }

    public func newDraft() { draft = LaunchTemplateDraft(agent: agent) }

    public func edit(_ t: LaunchTemplate) { draft = LaunchTemplateDraft(t) }

    @discardableResult
    public func saveDraft() -> Bool {
        guard let d = draft, d.isValid, templates.save(d.template) else { return false }
        selectedTemplateId = d.id
        draft = nil
        return true
    }

    public func deleteDraft() {
        guard let d = draft else { return }
        templates.delete(d.id)
        if selectedTemplateId == d.id { selectedTemplateId = nil }
        draft = nil
    }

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
        return LaunchRequest(machine: machineId, cwd: projectPath, agent: agent, model: model, template: selectedTemplate, project: projectPath)
    }

    public func prepare() async -> LaunchRequest? {
        guard canCreate else { return nil }
        creating = true
        error = nil
        defer { creating = false }
        guard let change = await ensureAccount() else { return nil }
        guard worktree else { return LaunchRequest(machine: machineId, cwd: projectPath, agent: agent, model: model, template: selectedTemplate, project: projectPath) }
        guard let repo = projectPath, let path = worktreePath else {
            await revertAccount(change)
            return nil
        }
        do {
            try await git.addWorktree(repo: repo, path: path, branch: branchName)
        } catch GitError.rejected(let s) {
            error = s
            await revertAccount(change)
            return nil
        } catch {
            self.error = L.s(error as? GitError == .invalidName ? "launch.worktree.invalid" : "launch.worktree.failed")
            await revertAccount(change)
            return nil
        }
        return LaunchRequest(machine: machineId, cwd: path, agent: agent, model: model, template: selectedTemplate, project: repo)
    }
}
