import Foundation

public struct SettingsEnv: Sendable, Equatable {
    public var remote: Bool
    public var devices: Bool

    public init(remote: Bool = true, devices: Bool = true) {
        self.remote = remote
        self.devices = devices
    }

    public static let mac = SettingsEnv()
}

public struct SettingsPageLock: Sendable, Equatable {
    public let reasonKey: String
    public let actionKey: String
    public let target: SettingsPage
}

public enum SettingsGate {
    public static let flashSeconds = 1.4

    public static func visible(_ page: SettingsPage, _ env: SettingsEnv) -> Bool {
        switch page {
        case .remote: env.remote
        case .devices: env.devices || env.remote
        default: true
        }
    }

    public static func lock(_ page: SettingsPage, _ env: SettingsEnv) -> SettingsPageLock? {
        guard !visible(page, env) else { return nil }
        switch page {
        case .remote: return SettingsPageLock(reasonKey: "v117set.lock.remote.reason", actionKey: "v117set.lock.openGeneral", target: .general)
        case .devices: return SettingsPageLock(reasonKey: "v117set.lock.devices.reason", actionKey: "v117set.lock.openGeneral", target: .general)
        default: return nil
        }
    }

    public static func load(_ raw: String?, _ env: SettingsEnv) -> SettingsPage {
        guard let raw, let page = SettingsPage.parse(raw), visible(page, env) else { return .general }
        return page
    }

    public static func hits(_ all: [SettingsEntry], _ env: SettingsEnv) -> [SettingsEntry] {
        all.filter { visible($0.page, env) }
    }
}
