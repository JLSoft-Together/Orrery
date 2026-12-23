import Foundation

public struct SettingsTab: Sendable, Equatable, Identifiable {
    public let id: String
    public let titleKey: String

    public init(_ id: String) {
        self.id = id
        titleKey = "k1.tab.\(id)"
    }
}

public extension SettingsPage {
    var tabs: [SettingsTab] {
        let ids: [String] = switch self {
        case .appearance: ["theme", "layout"]
        case .agents: ["session", "accounts", "hooks"]
        case .notify: ["events", "quiet", "remind", "push"]
        case .remote: ["phones", "away", "share", "security"]
        case .telegram: ["bot", "times", "routes", "templates"]
        case .general, .terminal, .devices, .shortcuts, .about: []
        }
        return ids.map(SettingsTab.init)
    }

    var firstTab: String { tabs.first?.id ?? "" }

    var gate: SettingsGateKind? {
        switch self {
        case .remote: .remote
        case .devices: .devices
        default: nil
        }
    }

    func tab(of entry: String) -> String {
        switch (self, entry) {
        case (.appearance, "zoom"), (.appearance, "density"), (.appearance, "uiFont"), (.appearance, "codeFont"), (.appearance, "motion"), (.appearance, "footerSys"): "layout"
        case (.agents, "accounts"), (.agents, "github"): "accounts"
        case (.agents, "statusLine"), (.agents, "hooks"): "hooks"
        case (.notify, "quiet"), (.notify, "idle"): "quiet"
        case (.notify, "break"), (.notify, "stuck"), (.notify, "contextWarn"), (.notify, "budget"): "remind"
        case (.notify, "phone"): "push"
        case (.remote, "remoteLog"), (.remote, "remoteTrust"): "security"
        default: firstTab
        }
    }
}
