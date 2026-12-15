import Foundation
import Synchronization
@preconcurrency import OrreryFFI

final class MonitorRelay: MonitorObserver, Sendable {
    private struct State {
        var cont: AsyncStream<SourceUpdate>.Continuation?
        var pending: [String] = []
    }

    private let state = Mutex(State())

    func onMessage(json: String) {
        state.withLock { s in
            guard let cont = s.cont else {
                s.pending.append(json)
                return
            }
            Self.forward(json, to: cont)
        }
    }

    func open(_ cont: AsyncStream<SourceUpdate>.Continuation, snapshot: String) {
        state.withLock { s in
            Self.forward(snapshot, to: cont)
            for m in s.pending { Self.forward(m, to: cont) }
            s.pending.removeAll()
            s.cont = cont
        }
    }

    func close() {
        state.withLock { s in
            s.cont = nil
            s.pending.removeAll()
        }
    }

    func deliver(_ json: String) {
        state.withLock { s in
            guard let cont = s.cont else { return }
            Self.forward(json, to: cont)
        }
    }

    static func forward(_ json: String, to cont: AsyncStream<SourceUpdate>.Continuation) {
        if let parsed = MonitorWire.parse(json) { cont.yield(.message(parsed)) }
    }
}

public final class FfiCoreSource: SessionSource {
    public let label = "core"
    private let slot: CoreSlot
    private let relay = MonitorRelay()
    private let tap = Mutex<MonitorTapFfi?>(nil)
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
        guard let host = await slot.current() else { return }
        let relay = relay
        let reply = try? host.handle.monitorSend(json: text, observer: relay)
        if let reply = reply ?? nil { relay.deliver(reply) }
    }

    private func run(_ cont: AsyncStream<SourceUpdate>.Continuation) async {
        cont.yield(.state(.connecting))
        guard let host = await slot.wait() else {
            cont.yield(.state(.offline(retryIn: 0)))
            cont.finish()
            return
        }
        var attempt = 0
        while !Task.isCancelled {
            if let opened = host.handle.monitorAttach(observer: relay) {
                tap.withLock { $0 = opened }
                cont.yield(.state(.live))
                relay.open(cont, snapshot: opened.snapshot())
                feed.attach(host.handle.vm())
                await Self.park()
                feed.detach()
                relay.close()
                opened.close()
                tap.withLock { $0 = nil }
                break
            }
            let delay = DevCoreSource.backoff(attempt)
            attempt += 1
            cont.yield(.state(.offline(retryIn: delay)))
            try? await Task.sleep(for: .seconds(delay))
        }
        cont.finish()
    }

    private static func park() async {
        while !Task.isCancelled {
            try? await Task.sleep(for: .seconds(3600))
        }
    }
}
