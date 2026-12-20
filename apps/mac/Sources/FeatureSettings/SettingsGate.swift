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

    public static func open(_ gate: SettingsGateKind?, _ env: SettingsEnv) -> Bool {
        switch gate {
        case .remote: env.remote
        case .devices: env.devices || env.remote
        case nil: true
        }
    }

    public static func lock(_ gate: SettingsGateKind, _ env: SettingsEnv) -> SettingsPageLock? {
        guard !open(gate, env) else { return nil }
        switch gate {
        case .remote: return SettingsPageLock(reasonKey: "v117set.lock.remote.reason", actionKey: "v117set.lock.openGeneral", target: .general)
        case .devices: return SettingsPageLock(reasonKey: "v117set.lock.devices.reason", actionKey: "v117set.lock.openGeneral", target: .general)
        }
    }

    public static func load(_ raw: String?, _ env: SettingsEnv) -> SettingsPage {
        guard let raw, let page = SettingsPage.parse(raw) else { return .general }
        return page
    }

    public static func hits(_ all: [SettingsEntry], _ env: SettingsEnv) -> [SettingsEntry] {
        all.filter { open($0.gate, env) }
    }
}
