import Foundation
import Synchronization
@preconcurrency import OrreryFFI

final class EntityGate: Sendable {
    private let last = Mutex<ConnectionState?>(.connecting)

    func updates(_ e: CoreEntities) -> [SourceUpdate] {
        last.withLock { CoreEntities.updates(e, last: &$0) }
    }
}

public final class FfiCoreSource: SessionSource {
    public let label = "core"
    private let slot: CoreSlot
    private let feed = FfiVmFeed()

    public init(slot: CoreSlot) {
        self.slot = slot
    }

    public var derived: (any DerivedFeed)? { feed }

    public func updates() -> AsyncStream<SourceUpdate> {
        AsyncStream(bufferingPolicy: .unbounded) { cont in
            let runner = Task { await self.run(cont) }
            cont.onTermination = { _ in runner.cancel() }
        }
    }

    public func send(_ text: String) async {
        if feed.send(text) { return }
        guard let host = await slot.current() else { return }
        _ = try? host.handle.vm().send(json: text)
    }

    private func run(_ cont: AsyncStream<SourceUpdate>.Continuation) async {
        cont.yield(.state(.connecting))
        guard let host = await slot.wait() else {
            cont.yield(.state(.offline(retryIn: 0)))
            cont.finish()
            return
        }
        let gate = EntityGate()
        feed.attach(host.handle.vm()) { entities in
            for u in gate.updates(entities) { cont.yield(u) }
        }
        await Self.park()
        feed.detach()
        cont.finish()
    }

    private static func park() async {
        while !Task.isCancelled {
            try? await Task.sleep(for: .seconds(3600))
        }
    }
}
