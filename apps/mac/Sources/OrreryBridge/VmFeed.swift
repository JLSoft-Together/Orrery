import Foundation
import Synchronization
@preconcurrency import OrreryFFI

public protocol DerivedFeed: Sendable {
    func frames() -> AsyncStream<CoreDerived>
    func setRailContext(_ json: String?)
    func setInboxContext(_ json: String)
    func setUsageQuery(_ json: String)
}

public final class FfiVmFeed: VmObserver, DerivedFeed, Sendable {
    typealias EntitySink = @Sendable (CoreEntities) -> Void

    private struct State {
        var vm: VmHandleFfi?
        var sink: EntitySink?
        var guards: [ObserveGuardFfi] = []
        var cont: AsyncStream<CoreDerived>.Continuation?
        var derived = CoreDerived()
        var rail: String?
        var inbox: String?
        var usage: String?
    }

    private let state = Mutex(State())

    public init() {}

    public func frames() -> AsyncStream<CoreDerived> {
        AsyncStream(bufferingPolicy: .bufferingNewest(1)) { cont in
            state.withLock { s in
                s.cont = cont
                cont.yield(s.derived)
            }
            cont.onTermination = { [weak self] _ in self?.state.withLock { $0.cont = nil } }
        }
    }

    func attach(_ vm: VmHandleFfi, entities: EntitySink? = nil) {
        let contexts = state.withLock { s -> (String?, String?, String?) in
            s.vm = vm
            s.sink = entities
            return (s.rail, s.inbox, s.usage)
        }
        vm.start(observer: self)
        let guards = [VmViewDto.header, .rail, .inbox, .usage].map { vm.observe(view: $0) }
        state.withLock { $0.guards = guards }
        if let rail = contexts.0 { try? vm.setRailContext(json: rail) }
        if let inbox = contexts.1 { try? vm.setInboxContext(json: inbox) }
        if let usage = contexts.2 { try? vm.setUsageQuery(json: usage) }
    }

    func detach() {
        let vm = state.withLock { s -> VmHandleFfi? in
            s.guards.removeAll()
            s.sink = nil
            let vm = s.vm
            s.vm = nil
            return vm
        }
        vm?.stop()
    }

    public func onFrame(frame: FrameDto) {
        let entities = CoreEntities(frame: frame)
        let sink = state.withLock { s -> EntitySink? in
            s.derived.apply(frame)
            if let e = frame.entities { s.derived.store(terminals: e.terminals) }
            s.cont?.yield(s.derived)
            return s.sink
        }
        if let entities, let sink { sink(entities) }
    }

    func send(_ json: String) -> Bool {
        guard let vm = state.withLock({ $0.vm }) else { return false }
        return (try? vm.send(json: json)) != nil
    }

    public func setRailContext(_ json: String?) {
        let vm = state.withLock { s -> VmHandleFfi? in
            s.rail = json
            return s.vm
        }
        try? vm?.setRailContext(json: json)
    }

    public func setInboxContext(_ json: String) {
        let vm = state.withLock { s -> VmHandleFfi? in
            s.inbox = json
            return s.vm
        }
        try? vm?.setInboxContext(json: json)
    }

    public func setUsageQuery(_ json: String) {
        let vm = state.withLock { s -> VmHandleFfi? in
            s.usage = json
            return s.vm
        }
        try? vm?.setUsageQuery(json: json)
    }
}
