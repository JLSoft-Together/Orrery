import Foundation
import OrreryUI
import FeatureRail

public enum AppRailRoute {
    public static func page(for id: String) -> AppPage? {
        switch id {
        case AppRailStops.workspace.id: .workspace
        case AppRailStops.inbox.id: .inbox
        case AppRailStops.orbit.id: .orbit
        case AppRailStops.usage.id: .usage
        case AppRailStops.run.id: .run
        case AppRailStops.devices.id: .devices
        case AppRailStops.disk.id: .disk
        case AppRailStops.history.id: .history
        case AppRailStops.settings.id: .settings
        default: nil
        }
    }

    public static func stop(for page: AppPage) -> String {
        switch page {
        case .workspace: AppRailStops.workspace.id
        case .inbox: AppRailStops.inbox.id
        case .orbit: AppRailStops.orbit.id
        case .usage: AppRailStops.usage.id
        case .run: AppRailStops.run.id
        case .devices: AppRailStops.devices.id
        case .disk: AppRailStops.disk.id
        case .history: AppRailStops.history.id
        case .settings: AppRailStops.settings.id
        }
    }

    static func command(for page: AppPage) -> CommandId? {
        switch page {
        case .inbox: .needsYou
        case .orbit: .orbit
        case .usage: .usage
        case .run: .run
        case .devices: .devices
        case .disk: .disk
        case .history: .history
        case .workspace, .settings: nil
        }
    }
}

extension AppModel {
    public var appRailSelected: String { AppRailRoute.stop(for: page) }

    public func selectAppRail(_ stop: AppRailStop) {
        if stop.id == AppRailStops.help.id {
            showHelp()
            return
        }
        guard let target = AppRailRoute.page(for: stop.id), target != page else { return }
        if page == .settings { closeSettings() }
        guard target != page else { return }
        if target == .settings {
            openSettings()
        } else if let cmd = AppRailRoute.command(for: target) {
            perform(cmd, via: .mouse)
        } else {
            page = target
        }
    }
}
