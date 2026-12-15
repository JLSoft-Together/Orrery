import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class SettingsModel {
    public static let fontRange = 10...22
    public static let defaultFontSize = 13

    public let theme: ThemeStore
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
