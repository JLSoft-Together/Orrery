import Foundation
import FeatureSettings

extension AppModel {
    public var settingsOpen: Bool { page == .settings }

    public func openSettings(_ target: String? = nil) {
        if let target { settings.navigate(to: target) }
        if compact { compact = false }
        guard page != .settings else { return }
        overlay = nil
        settingsReturn = page
        page = .settings
    }

    public func openConnectSheet(_ dialog: SettingsDialog) {
        if compact { compact = false }
        overlay = nil
        settings.open(dialog)
    }

    public func closeSettings() {
        guard page == .settings else { return }
        settings.query = ""
        settings.shortcuts.stop()
        let back = settingsReturn == .settings ? AppPage.workspace : settingsReturn
        page = back == .orbit && !orbitEnabled ? .workspace : back
    }

    public func toggleSettings() {
        if page == .settings { closeSettings() } else { openSettings() }
    }

    public func settingsEscape() {
        guard page == .settings else { return }
        if settings.dropAsks() { return }
        if !settings.query.isEmpty {
            settings.query = ""
        } else {
            closeSettings()
        }
    }
}
