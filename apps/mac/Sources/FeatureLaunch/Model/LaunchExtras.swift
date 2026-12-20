import Foundation
import OrreryBridge

public struct LaunchSoon: Equatable, Sendable {
    public var provider: LaunchAgent
    public var minutes: Int
}

public enum LaunchLimits {
    public static let soonSeconds: TimeInterval = 30 * 60

    public static func soon(agent: LaunchAgent, claude: PlanLimits?, codex: PlanLimits?, now: Date) -> LaunchSoon? {
        let limits: PlanLimits?
        switch agent {
        case .claude: limits = claude
        case .codex: limits = codex
        case .shell: return nil
        }
        let times = [limits?.fiveHour, limits?.sevenDay].compactMap { $0?.forecast?.fullAt }.compactMap { Format.date($0) }
        let upcoming = times.map { $0.timeIntervalSince(now) }.filter { $0 > 0 && $0 <= soonSeconds }.min()
        return upcoming.map { LaunchSoon(provider: agent, minutes: max(1, Int(($0 + 30) / 60))) }
    }
}

public struct LaunchRecent: Equatable, Sendable {
    public static let max = 8
    public static let key = "ccm.mac.launch.recent.v1"

    public static func touch(_ list: [String], path: String) -> [String] {
        Array(([path] + list.filter { $0 != path }).prefix(max))
    }

    public static func record(_ path: String, defaults: UserDefaults) {
        defaults.set(touch(defaults.stringArray(forKey: key) ?? [], path: path), forKey: key)
    }

    public static func visible(_ list: [String], known: [String]) -> [String] {
        let set = Set(known)
        return list.filter { set.contains($0) }
    }
}
