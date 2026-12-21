import Foundation

public enum Prefs {
    public static let launchAgent = "ccm.mac.launch.agent.v1"
    public static let terminalFontSize = "ccm.mac.term.fontSize.v1"
    public static let language = "ccm.mac.lang.v1"
    public static let notifications = "ccm.mac.notify.enabled.v1"
    public static let notifyProjects = "ccm.notify.projects"
    public static let notifyProjectsMigrated = "ccm.mac.notify.projects.migrated.v1"
    public static let codeWrap = "ccm.mac.code.wrap.v1"
    public static let terminalFontSizeDefault = 14

    public static func registered(_ defaults: UserDefaults) -> UserDefaults {
        defaults.register(defaults: [terminalFontSize: terminalFontSizeDefault])
        return defaults
    }

    public static func diffComments(_ repo: String) -> String {
        "ccm.mac.diffComments.v1.\(repo)"
    }

    public static func launchModel(_ agent: LaunchAgent) -> String {
        "ccm.mac.launch.model.v1.\(agent.rawValue)"
    }
}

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

    public var models: [LaunchModel] {
        switch self {
        case .claude: [.cliDefault, LaunchModel("opus"), LaunchModel("sonnet"), LaunchModel("haiku")]
        case .codex: [.cliDefault, LaunchModel("gpt-5-codex"), LaunchModel("gpt-5")]
        case .shell: []
        }
    }

    var modelFlag: String {
        self == .codex ? "-m" : "--model"
    }

    public func command(model: LaunchModel?) -> String? {
        guard let base = command else { return nil }
        guard let model, let id = model.cliName, models.contains(model) else { return base }
        return "\(base) \(modelFlag) \(id)"
    }
}

public struct LaunchModel: Sendable, Hashable, Identifiable {
    public static let cliDefault = LaunchModel(nil)

    public var cliName: String?
    public var id: String { cliName ?? "default" }

    public init(_ cliName: String?) {
        self.cliName = cliName
    }
}

public enum AgentCommand {
    public static let codexReview = "codex review --uncommitted"

    public static func isAgent(_ command: String) -> Bool {
        let head = command.split(separator: " ").first.map(String.init) ?? ""
        return (head == "claude" || head == "codex") && command != codexReview
    }

    public static func isSafe(_ command: String) -> Bool {
        let tokens = command.split(separator: " ", omittingEmptySubsequences: false)
        guard !tokens.isEmpty else { return false }
        return tokens.allSatisfy { t in
            !t.isEmpty && t.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "-" || $0 == "." || $0 == "_") }
        }
    }
}
