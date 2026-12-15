import Foundation
@preconcurrency import OrreryFFI

public enum CoreBootError: Error, Equatable, Sendable {
    case portInUse
    case start(String)
    case config(String)
    case unavailable(String)

    init(_ error: any Error) {
        guard let e = error as? OrreryError else {
            self = .start(String(describing: type(of: error)))
            return
        }
        switch e {
        case .PortInUse: self = .portInUse
        case .Start(let reason): self = .start(reason)
        case .Config(let reason): self = .config(reason)
        case .Unavailable(let reason): self = .unavailable(reason)
        }
    }
}

public enum CoreEnv {
    public static let port = "4427"
    public static let dataFolder = "ccm-native-dev"
    public static let reserved: Set<String> = ["4317", "4419"]

    public static func defaults(_ env: [String: String], appSupport: URL) -> [String: String] {
        var out: [String: String] = [:]
        if (env["CCM_DATA_DIR"] ?? "").isEmpty {
            out["CCM_DATA_DIR"] = appSupport.appendingPathComponent(dataFolder, isDirectory: true).path
        }
        let asked = env["CCM_PORT"] ?? ""
        if asked.isEmpty || reserved.contains(asked) { out["CCM_PORT"] = port }
        return out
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
        return defaults(ProcessInfo.processInfo.environment, appSupport: base)
    }
}

public final class CoreHost: Sendable {
    public let handle: CoreHandle

    init(handle: CoreHandle) {
        self.handle = handle
    }

    public static func prepare(version: String, args: [String], env: [String: String] = [:]) async throws(CoreBootError) -> CoreHost {
        do {
            return CoreHost(handle: try await corePrepareEnv(cfg: HostConfigDto(version: version, args: args), env: env, inherit: true))
        } catch {
            throw CoreBootError(error)
        }
    }

    public func attach(ui: any HostUiCallback, fx: any UiEffectsCallback) {
        handle.attach(ui: ui, fx: fx)
    }

    public func boot() throws(CoreBootError) {
        do {
            try handle.boot()
        } catch {
            throw CoreBootError(error)
        }
    }

    public func shutdown() {
        handle.shutdown()
    }

    public var dataDir: String { handle.dataDir() }
}

public actor CoreSlot {
    public enum Phase: Sendable, Equatable {
        case waiting, ready, failed
    }

    private var host: CoreHost?
    private var failed = false
    private var waiters: [CheckedContinuation<CoreHost?, Never>] = []

    public init() {}

    public var phase: Phase {
        if host != nil { return .ready }
        return failed ? .failed : .waiting
    }

    public func set(_ host: CoreHost) {
        guard self.host == nil, !failed else { return }
        self.host = host
        resume(host)
    }

    public func fail() {
        guard host == nil else { return }
        failed = true
        resume(nil)
    }

    public func current() -> CoreHost? { host }

    public func wait() async -> CoreHost? {
        if let host { return host }
        if failed { return nil }
        return await withCheckedContinuation { waiters.append($0) }
    }

    private func resume(_ value: CoreHost?) {
        let all = waiters
        waiters.removeAll()
        for w in all { w.resume(returning: value) }
    }
}

public enum CoreLog {
    public static func line(_ level: String, _ text: String) {
        logLine(level: level, tag: "mac", text: text)
    }

    public static func adoptLoginShellPath() {
        macAdoptLoginShellPath()
    }
}
