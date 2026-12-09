@preconcurrency import OrreryFFI
import os

public struct FrameSample: Sendable {
    public let seq: Int
    public let rev: UInt64
    public let full: Bool
    public let upserted: Int
    public let agents: Int
    public let events: UInt32
    public let emitNs: UInt64
    public let recvNs: UInt64
    public let applyStartNs: UInt64
    public let applyEndNs: UInt64

    public var totalMs: Double { Double(applyEndNs &- emitNs) / 1_000_000 }
    public var applyMs: Double { Double(applyEndNs &- applyStartNs) / 1_000_000 }
}

@MainActor
public final class StreamRunner {
    public let store = MonitorStore()
    public let vm: VmHandleFfi
    public let bridge: FrameBridge
    public var recording = true
    public private(set) var samples: [FrameSample] = []
    public private(set) var appliedRevs: [UInt64] = []
    public var keepRevs = false
    private var consumer: Task<Void, Never>?
    private var seq = 0
    private let signposter = OSSignposter(subsystem: "dev.ccm.spike.s6", category: .pointsOfInterest)

    public init(config: PumpConfig) throws {
        let vm = try VmHandleFfi(cfg: config)
        self.vm = vm
        bridge = FrameBridge(onOverflow: { [weak vm] in vm?.resync() })
        samples.reserveCapacity(4096)
    }

    public func start() throws {
        store.onGap = { [weak self] in self?.vm.resync() }
        let bridge = self.bridge
        consumer = Task { @MainActor [weak self] in
            for await env in bridge.frames {
                guard let self else { return }
                self.handle(env)
            }
        }
        try vm.start(observer: bridge)
    }

    private func handle(_ env: FrameEnvelope) {
        guard bridge.accept(env) else { return }
        let state = signposter.beginInterval("apply")
        let t0 = Clock.ns()
        let ok = store.apply(env.frame)
        let t1 = Clock.ns()
        signposter.endInterval("apply", state)
        guard ok else { return }
        if keepRevs { appliedRevs.append(env.frame.rev) }
        guard recording else { return }
        seq += 1
        samples.append(FrameSample(
            seq: seq,
            rev: env.frame.rev,
            full: env.frame.full,
            upserted: env.frame.changes.upserted.count,
            agents: env.frame.changes.agentsUpserted.count,
            events: env.frame.events,
            emitNs: env.frame.emitNs,
            recvNs: env.recvNs,
            applyStartNs: t0,
            applyEndNs: t1
        ))
    }

    public func resetSamples() {
        samples.removeAll(keepingCapacity: true)
        seq = 0
    }

    public func stop() async {
        vm.stop()
        bridge.finish()
        await consumer?.value
        consumer = nil
    }

    public func cancelConsumer() {
        consumer?.cancel()
    }
}

@MainActor
public final class Heartbeat {
    public private(set) var lateMs: [Double] = []
    private var task: Task<Void, Never>?

    public init() {}

    public func start(periodMs: UInt64 = 8) {
        task = Task { @MainActor [weak self] in
            while !Task.isCancelled {
                let expected = Clock.ns() + periodMs * 1_000_000
                try? await Task.sleep(nanoseconds: periodMs * 1_000_000)
                let late = Double(Clock.ns() &- expected) / 1_000_000
                self?.lateMs.append(Swift.max(0, late))
            }
        }
    }

    public func stop() {
        task?.cancel()
        task = nil
    }

    public func reset() {
        lateMs.removeAll(keepingCapacity: true)
    }
}
