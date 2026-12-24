import Foundation
import OrreryUI

public struct AppRailStop: Sendable, Equatable, Identifiable {
    public let id: String
    public let icon: Icon
    public let titleKey: String

    public init(id: String, icon: Icon, titleKey: String) {
        self.id = id
        self.icon = icon
        self.titleKey = titleKey
    }

    public var title: String { L.s(titleKey) }
    public var testId: String { "app-rail-\(id)" }
}

public enum AppRailStops {
    public static let workspace = AppRailStop(id: "workspace", icon: .workspace, titleKey: "appRail.workspace")
    public static let inbox = AppRailStop(id: "inbox", icon: .inbox, titleKey: "appRail.inbox")
    public static let orbit = AppRailStop(id: "orbit", icon: .orbit, titleKey: "appRail.orbit")
    public static let usage = AppRailStop(id: "usage", icon: .usage, titleKey: "appRail.usage")
    public static let run = AppRailStop(id: "run", icon: .run, titleKey: "appRail.run")
    public static let devices = AppRailStop(id: "devices", icon: .device, titleKey: "appRail.devices")
    public static let disk = AppRailStop(id: "disk", icon: .disk, titleKey: "appRail.disk")
    public static let history = AppRailStop(id: "history", icon: .history, titleKey: "appRail.history")
    public static let settings = AppRailStop(id: "settings", icon: .settings, titleKey: "appRail.settings")
    public static let help = AppRailStop(id: "help", icon: .help, titleKey: "appRail.help")

    public static let pages: [AppRailStop] = [workspace, inbox, orbit, usage, run, devices, disk, history]
    public static let footer: [AppRailStop] = [settings, help]
    public static func visiblePages(orbit: Bool) -> [AppRailStop] {
        pages.filter { orbit || $0.id != Self.orbit.id }
    }

    public static var all: [AppRailStop] { pages + footer }

    public static func stop(_ id: String) -> AppRailStop? {
        all.first { $0.id == id }
    }

    public static func label(_ stop: AppRailStop, count: Int) -> String {
        guard stop.id == inbox.id, count > 0 else { return stop.title }
        return L.f("appRail.inboxCount", count)
    }
}
