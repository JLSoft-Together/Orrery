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
    private struct State {
        var vm: VmHandleFfi?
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

    func attach(_ vm: VmHandleFfi) {
        let contexts = state.withLock { s -> (String?, String?, String?) in
            s.vm = vm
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
            let vm = s.vm
            s.vm = nil
            return vm
        }
        vm?.stop()
    }

    public func onFrame(frame: FrameDto) {
        let (ids, vm) = state.withLock { s -> ([String], VmHandleFfi?) in
            let ids = s.derived.apply(frame)
            s.cont?.yield(s.derived)
            return (ids, s.vm)
        }
        guard !ids.isEmpty, let vm else { return }
        Task.detached(priority: .utility) { [weak self] in
            let json = vm.terminalsJson(ids: ids)
            self?.state.withLock { s in
                s.derived.store(terminals: json)
                s.cont?.yield(s.derived)
            }
        }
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
