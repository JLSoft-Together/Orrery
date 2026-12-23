import Foundation
@preconcurrency import OrreryFFI
import Synchronization

public enum CoreIdentity: Sendable, Equatable {
    case dev, real
}

public enum CoreEnv {
    public static let port = "4427"
    public static let dataFolder = "ccm-native-dev"
    public static let keyring = "Orrery Dev"
    public static let reserved: Set<String> = ["4317", "4419"]

    public static let realPort = "4317"
    public static let realDataFolder = "ccm"
    public static let realKeyring = "Orrery"
    public static let releaseBundles: Set<String> = ["dev.ccm.monitor", "dev.ccm.monitor.preview"]
    static let testMarks = ["ORRERY_SNAPSHOT_DIR", "ORRERY_E2E", "ORRERY_E2E_TOKEN", "CCM_E2E_ISOLATED", "XCTestConfigurationFilePath"]

    private static let claimed = Mutex<CoreIdentity>(.dev)

    public static var identity: CoreIdentity { claimed.withLock { $0 } }

    public static func identity(releaseBuild: Bool, bundleId: String?, env: [String: String]) -> CoreIdentity {
        guard releaseBuild, let bundleId, releaseBundles.contains(bundleId), SourceFactory.kind(env) == .core else { return .dev }
        return testMarks.contains { filled(env, $0) != nil } ? .dev : .real
    }

    public static func keychain(_ identity: CoreIdentity, env: [String: String] = [:]) -> KeychainDto {
        if identity == .real { return .real }
        return testMarks.contains { filled(env, $0) != nil } ? .memory : .isolated
    }

    public static func claim(_ id: CoreIdentity) {
        claimed.withLock { $0 = id }
        if id == .dev { applyDefaults() }
    }

    static func filled(_ env: [String: String], _ key: String) -> String? {
        guard let v = env[key]?.trimmingCharacters(in: .whitespacesAndNewlines), !v.isEmpty else { return nil }
        return v
    }

    public static func defaults(_ env: [String: String], appSupport: URL, identity: CoreIdentity = .dev) -> [String: String] {
        let real = identity == .real
        let realDir = appSupport.appendingPathComponent(realDataFolder, isDirectory: true)
        var out: [String: String] = [:]
        let dir = filled(env, "CCM_DATA_DIR")
        if dir.map({ !real && same($0, realDir) }) ?? true {
            out["CCM_DATA_DIR"] = real ? realDir.path : appSupport.appendingPathComponent(dataFolder, isDirectory: true).path
        }
        let asked = filled(env, "CCM_PORT")
        if asked.map({ !real && reserved.contains($0) }) ?? true { out["CCM_PORT"] = real ? realPort : port }
        let ring = filled(env, "CCM_KEYRING_SERVICE")
        if ring.map({ !real && $0 == realKeyring }) ?? true { out["CCM_KEYRING_SERVICE"] = real ? realKeyring : keyring }
        return out
    }

    private static func same(_ path: String, _ dir: URL) -> Bool {
        let key = { (u: URL) in u.resolvingSymlinksInPath().standardizedFileURL.path.lowercased() }
        return key(URL(fileURLWithPath: path)) == key(dir)
    }

    public static func apply(_ vars: [String: String]) {
        for (k, v) in vars { setenv(k, v, 1) }
    }

    public static func applyDefaults() {
        apply(processDefaults())
    }

    public static func processDefaults() -> [String: String] {
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? URL(fileURLWithPath: NSHomeDirectory()).appendingPathComponent("Library/Application Support")
        return defaults(ProcessInfo.processInfo.environment, appSupport: base, identity: identity)
    }

    public static func ownsRealData(_ id: CoreIdentity, env: [String: String]) -> Bool {
        id == .real && filled(env, "CCM_DATA_DIR") == nil
    }

    public static func resolvedPort(env: [String: String], defaults: [String: String]) -> UInt16? {
        (defaults["CCM_PORT"] ?? filled(env, "CCM_PORT")).flatMap { UInt16($0) }
    }
}
