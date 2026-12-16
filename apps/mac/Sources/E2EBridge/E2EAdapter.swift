import Foundation
import OrreryBridge
@preconcurrency import OrreryFFI
import Synchronization

public final class E2EAdapter: E2eAdapterCallback {
    let router: E2ERouter
    let version: String
    let build: String
    let deadline: DispatchTimeInterval
    let coreProvider: (@Sendable () -> CoreHandle?)?

    public init(router: E2ERouter, version: String, build: String, deadline: DispatchTimeInterval = .seconds(120), core: (@Sendable () -> CoreHandle?)? = nil) {
        coreProvider = core
        self.router = router
        self.version = version
        self.build = build
        self.deadline = deadline
    }

    public func core() -> CoreHandle? {
        coreProvider?()
    }

    public func info() -> E2eInfoDto {
        E2eInfoDto(app: "orrery-mac", version: version, os: "macos", build: build)
    }

    public func targetsAgentPane(cmdJson: String) -> Bool {
        let router = router
        return MainHop.run { router.targetsAgentPane() }
    }

    public func handle(cmdJson: String) -> String {
        guard let v = E2EJSON.parse(cmdJson), let name = v["cmd"]?.string else {
            return E2EJSON.fail(.badArgs("bad command json"))
        }
        let args = v.at("args") ?? .obj([:])
        let slot = Mutex<String?>(nil)
        let done = DispatchSemaphore(value: 0)
        let router = router
        Task { @MainActor in
            let out: String
            do throws(E2EFailure) {
                out = E2EJSON.ok(try await router.run(name: name, args: args))
            } catch {
                out = E2EJSON.fail(error)
            }
            slot.withLock { $0 = out }
            done.signal()
        }
        if done.wait(timeout: .now() + deadline) == .timedOut {
            return E2EJSON.fail(E2EFailure(.timeout, "\(name) did not finish on the main thread", timeoutMs: 120_000))
        }
        return slot.withLock { $0 } ?? E2EJSON.fail(.badArgs("no reply"))
    }
}
