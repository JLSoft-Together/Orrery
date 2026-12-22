import Foundation
@preconcurrency import OrreryFFI

public protocol AppFlagsPort: Sendable {
    func save(_ flags: [String: Bool])
}

public final class FfiAppFlagsPort: AppFlagsPort, Sendable {
    private let queue: AsyncStream<[String: Bool]>.Continuation

    public init(slot: CoreSlot) {
        let (stream, continuation) = AsyncStream<[String: Bool]>.makeStream(bufferingPolicy: .bufferingNewest(1))
        queue = continuation
        Task.detached(priority: .userInitiated) {
            for await flags in stream {
                guard let host = await slot.wait() else { continue }
                if !appFlagsSave(core: host.handle, flags: flags) { CoreLog.line("error", "settings switches not stored in the core") }
            }
        }
    }

    deinit {
        queue.finish()
    }

    public func save(_ flags: [String: Bool]) { queue.yield(flags) }
}
