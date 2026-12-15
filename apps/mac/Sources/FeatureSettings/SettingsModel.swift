import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum SettingsPage: String, Sendable, CaseIterable, Identifiable {
    case general, shortcuts, accounts, help

    public var id: String { rawValue }

    public var icon: Icon {
        switch self {
        case .general: .settings
        case .shortcuts: .keyboard
        case .accounts: .account
        case .help: .help
        }
    }
}

public struct ShortcutEntry: Sendable, Equatable, Identifiable {
    public var command: CommandId
    public var display: String?
    public var id: String { command.rawValue }

    public static func all() -> [ShortcutEntry] {
        CommandId.allCases.map { ShortcutEntry(command: $0, display: $0.shortcut?.display) }
    }
}

public struct AboutInfo: Sendable, Equatable {
    public var version: String
    public var build: String
    public var system: String

    public static func current(_ bundle: Bundle = .main) -> AboutInfo {
        let v = bundle.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "dev"
        let b = bundle.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? "0"
        let os = ProcessInfo.processInfo.operatingSystemVersion
        return AboutInfo(version: v, build: b, system: "macOS \(os.majorVersion).\(os.minorVersion).\(os.patchVersion)")
    }
}

@MainActor
@Observable
public final class SettingsModel {
    public static let fontRange = 10...22
    public static let defaultFontSize = 13

    public let theme: ThemeStore
    public var page: SettingsPage = .general
    public let shortcuts = ShortcutEntry.all()
    public let about = AboutInfo.current()
    public var language: AppLanguage {
        didSet {
            guard language != oldValue else { return }
            defaults.set(language.rawValue, forKey: Prefs.language)
            L.language = language
            onLanguage?()
        }
    }
    public var terminalFontSize: Int {
        didSet {
            guard terminalFontSize != oldValue, Self.fontRange.contains(terminalFontSize) else { return }
            defaults.set(terminalFontSize, forKey: Prefs.terminalFontSize)
            onFontSize?(terminalFontSize)
        }
    }
    public var defaultAgent: LaunchAgent {
        didSet { defaults.set(defaultAgent.rawValue, forKey: Prefs.launchAgent) }
    }
    public var notifications: Bool {
        didSet { defaults.set(notifications, forKey: Prefs.notifications) }
    }
    @ObservationIgnored public var onLanguage: (() -> Void)?
    @ObservationIgnored public var onFontSize: ((Int) -> Void)?
    @ObservationIgnored private let defaults: UserDefaults

    public init(theme: ThemeStore, defaults: UserDefaults = .standard) {
        self.theme = theme
        self.defaults = defaults
        language = Self.savedLanguage(defaults)
        terminalFontSize = Self.savedFontSize(defaults)
        defaultAgent = defaults.string(forKey: Prefs.launchAgent).flatMap(LaunchAgent.init(rawValue:)) ?? .claude
        notifications = defaults.object(forKey: Prefs.notifications) as? Bool ?? true
    }

    public func reload() {
        let agent = defaults.string(forKey: Prefs.launchAgent).flatMap(LaunchAgent.init(rawValue:)) ?? .claude
        if agent != defaultAgent { defaultAgent = agent }
    }

    public static func savedLanguage(_ defaults: UserDefaults) -> AppLanguage {
        defaults.string(forKey: Prefs.language).flatMap(AppLanguage.init(rawValue:)) ?? .system
    }

    public static func savedFontSize(_ defaults: UserDefaults) -> Int {
        let v = defaults.integer(forKey: Prefs.terminalFontSize)
        return fontRange.contains(v) ? v : defaultFontSize
    }
}
