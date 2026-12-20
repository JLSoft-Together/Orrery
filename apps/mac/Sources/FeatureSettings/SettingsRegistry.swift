import Foundation
import OrreryBridge
import OrreryUI

public enum SettingsPage: String, Sendable, CaseIterable, Identifiable {
    case general, appearance, terminal, agents, notify, connect, shortcuts, about

    public static let help = SettingsPage.about

    public var id: String { rawValue }

    public var icon: Icon {
        switch self {
        case .general: .settings
        case .appearance: .theme
        case .terminal: .terminal
        case .agents: .sessions
        case .notify: .notifications
        case .connect: .integrations
        case .shortcuts: .keyboard
        case .about: .info
        }
    }

    public var titleKey: String {
        switch self {
        case .general: "settings.page.general"
        case .appearance: "set.page.appearance"
        case .terminal: "set2.page.terminal"
        case .agents: "set2.page.agents"
        case .notify: "set.page.notify"
        case .connect: "set2.page.connect"
        case .shortcuts: "settings.page.shortcuts"
        case .about: "set2.page.about"
        }
    }

    public var detailKey: String { "set2.page.\(rawValue).detail" }

    public static let aliases: [String: SettingsPage] = [
        "help": .about, "data": .about, "access": .about, "disk": .about, "backup": .about,
        "workspace": .agents, "accounts": .agents, "editor": .terminal,
        "telegram": .connect, "phone": .connect, "remote": .connect, "devices": .connect,
        "integrations": .connect, "github": .connect, "deepseek": .connect,
        "reminders": .notify,
    ]

    public static func parse(_ raw: String) -> SettingsPage? {
        SettingsPage(rawValue: raw) ?? aliases[raw]
    }
}

public enum SettingsGateKind: String, Sendable, Equatable {
    case remote, devices
}

public struct SettingsEntry: Sendable, Equatable, Identifiable {
    public let id: String
    public let page: SettingsPage
    public let labelKey: String
    public let detailKey: String?
    public let longKey: String?
    public let words: String
    public let advanced: Bool
    public let gate: SettingsGateKind?

    public init(_ id: String, _ page: SettingsPage, _ labelKey: String, detail: String? = nil, long: String? = nil, words: String, advanced: Bool = false, gate: SettingsGateKind? = nil) {
        self.id = id
        self.page = page
        self.labelKey = labelKey
        self.detailKey = detail
        self.longKey = long
        self.words = words
        self.advanced = advanced
        self.gate = gate
    }

    static func pref(_ id: String, _ page: SettingsPage, advanced: Bool = false, words: String = "") -> SettingsEntry {
        let d = PrefDefs.def(id)
        return SettingsEntry(id, page, d?.label ?? id, detail: "set2.short.\(id)", long: d?.hint, words: "\(id) \(d?.key ?? "") \(words)", advanced: advanced)
    }
}

public enum SettingsRegistry {
    public static var index: [SettingsEntry] { SettingsIndex.entries }

    public static func entry(_ id: String) -> SettingsEntry? {
        index.first { $0.id == id }
    }

    public static func advancedIds(_ page: SettingsPage) -> [String] {
        index.filter { $0.page == page && $0.advanced }.map(\.id)
    }

    public static func fold(_ s: String) -> String {
        s.folding(options: [.diacriticInsensitive, .caseInsensitive, .widthInsensitive], locale: nil)
            .replacingOccurrences(of: "đ", with: "d")
            .replacingOccurrences(of: "Đ", with: "d")
            .lowercased()
    }

    public static func matches(_ foldedQuery: String, _ foldedHay: String) -> Bool {
        foldedQuery.split(whereSeparator: \.isWhitespace).allSatisfy { foldedHay.contains($0) }
    }

    public static func bilingual(_ key: String) -> String {
        "\(L.s(key, in: .en)) \(L.s(key, in: .vi))"
    }

    public static func haystack(_ e: SettingsEntry, label: (String) -> String) -> String {
        let keys = [e.labelKey, e.detailKey, e.longKey, e.page.titleKey].compactMap { $0 }
        let current = keys.map(label).joined(separator: " ")
        let both = keys.map(bilingual).joined(separator: " ")
        return "\(current) \(both) \(e.words) \(e.page.rawValue)"
    }

    public static func search(_ query: String, label: (String) -> String) -> [SettingsEntry] {
        let q = fold(query.trimmingCharacters(in: .whitespacesAndNewlines))
        guard !q.isEmpty else { return [] }
        let labelHits = index.filter { matches(q, fold("\(label($0.labelKey)) \(bilingual($0.labelKey))")) }
        let rest = index.filter { e in !labelHits.contains(e) && matches(q, fold(haystack(e, label: label))) }
        return labelHits + rest
    }
}
