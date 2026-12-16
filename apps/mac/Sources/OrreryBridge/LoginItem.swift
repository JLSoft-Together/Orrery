import Foundation
import ServiceManagement
@preconcurrency import OrreryFFI

public protocol LaunchAgentApi: Sendable {
    func state() -> Bool
    func enable() throws
    func disable() throws
}

public struct FfiLaunchAgent: LaunchAgentApi {
    public init() {}

    public func state() -> Bool { launchAgentState() }
    public func enable() throws { try launchAgentEnable() }
    public func disable() throws { try launchAgentDisable() }
}

public protocol LegacyLoginService: Sendable {
    var isRegistered: Bool { get }
    func unregister() throws
}

public struct SMAppLegacyLogin: LegacyLoginService {
    public init() {}

    public var isRegistered: Bool {
        let status = SMAppService.mainApp.status
        return status == .enabled || status == .requiresApproval
    }

    public func unregister() throws {
        try SMAppService.mainApp.unregister()
    }
}

public struct LoginItemService: Sendable {
    public static let retiredKey = "ccm.mac.login.smappservice.retired.v1"

    let agent: any LaunchAgentApi
    let legacy: any LegacyLoginService
    let packaged: @Sendable () -> Bool
    let log: @Sendable (String) -> Void

    public init(
        agent: any LaunchAgentApi = FfiLaunchAgent(),
        legacy: any LegacyLoginService = SMAppLegacyLogin(),
        packaged: @escaping @Sendable () -> Bool = { Bundle.main.bundleIdentifier != nil },
        log: @escaping @Sendable (String) -> Void = { CoreLog.line("warn", $0) }
    ) {
        self.agent = agent
        self.legacy = legacy
        self.packaged = packaged
        self.log = log
    }

    public func get() -> Bool? {
        guard packaged() else { return nil }
        return agent.state()
    }

    public func set(_ on: Bool) -> Bool? {
        guard packaged() else { return nil }
        do {
            if on { try agent.enable() } else { try agent.disable() }
        } catch {
            log("login item change failed")
        }
        return agent.state()
    }

    public func retireLegacy(defaults: UserDefaults = .standard) {
        guard packaged(), !defaults.bool(forKey: Self.retiredKey) else { return }
        if legacy.isRegistered {
            if !agent.state() {
                do { try agent.enable() } catch { log("login item migrate failed"); return }
            }
            do { try legacy.unregister() } catch { log("login item legacy unregister failed"); return }
        }
        defaults.set(true, forKey: Self.retiredKey)
    }
}

public enum LoginItem {
    public static let shared = LoginItemService()

    public static func get() -> Bool? { shared.get() }
    public static func set(_ on: Bool) -> Bool? { shared.set(on) }
    public static func retireLegacy() { shared.retireLegacy() }
}
