import Foundation
@preconcurrency import OrreryFFI

public final class CoreHost: Sendable {
    public let handle: CoreHandle

    init(handle: CoreHandle) {
        self.handle = handle
    }

    public static func prepare(version: String, args: [String], env: [String: String] = [:], keychain: KeychainDto = .memory) async throws(CoreBootError) -> CoreHost {
        do {
            return CoreHost(handle: try await corePrepareEnv(cfg: HostConfigDto(version: version, args: args), env: env, inherit: true, keychain: keychain))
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

    public func importLegacy(_ values: [String: String]) -> LegacyImportDto {
        handle.importLegacy(values: values)
    }

    public func migrateBridges() {
        handle.migrateBridges()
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
