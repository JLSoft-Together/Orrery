import Foundation
@preconcurrency import OrreryFFI

public struct FrameSequencer: Sendable, Equatable {
    public enum Verdict: Sendable, Equatable {
        case apply
        case drop
        case gap
    }

    public private(set) var rev: UInt64 = 0
    public private(set) var synced = false
    public private(set) var awaitingFull = false

    public init() {}

    public mutating func accept(rev next: UInt64, baseRev: UInt64, full: Bool) -> Verdict {
        if full {
            rev = next
            synced = true
            awaitingFull = false
            return .apply
        }
        if awaitingFull { return .drop }
        if synced, next <= rev { return .drop }
        if synced, baseRev == rev {
            rev = next
            return .apply
        }
        awaitingFull = true
        return .gap
    }

    public mutating func accept(_ frame: FrameDto) -> Verdict {
        accept(rev: frame.rev, baseRev: frame.baseRev, full: frame.full)
    }

    public mutating func reset() {
        self = FrameSequencer()
    }
}

public enum CancelScope {
    public static func run<T: Sendable>(_ body: @Sendable (CancelToken) async throws -> T) async rethrows -> T {
        let token = CancelToken()
        return try await withTaskCancellationHandler {
            try await body(token)
        } onCancel: {
            token.cancel()
        }
    }
}

public enum ViewObservation {
    public static func hold(_ acquire: @Sendable () -> AnyObject) async {
        let guardRef = acquire()
        while !Task.isCancelled {
            try? await Task.sleep(for: .seconds(3600))
        }
        withExtendedLifetime(guardRef) {}
    }

    public static func hold(vm: VmHandleFfi, view: VmViewDto) async {
        await hold { vm.observe(view: view) }
    }
}
