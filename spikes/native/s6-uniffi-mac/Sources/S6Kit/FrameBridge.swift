@preconcurrency import OrreryFFI
import Synchronization

public struct FrameEnvelope: Sendable {
    public let frame: FrameDto
    public let recvNs: UInt64
}

public final class FrameBridge: VmObserver {
    public static let maxQueued = 120

    public let frames: AsyncStream<FrameEnvelope>
    private let sink: AsyncStream<FrameEnvelope>.Continuation
    private let state = Mutex(QueueState())
    private let onOverflow: @Sendable () -> Void

    struct QueueState {
        var pending = 0
        var dropping = false
        var dropThroughRev: UInt64 = 0
        var overflows = 0
        var discarded = 0
        var received: UInt64 = 0
    }

    public init(onOverflow: @escaping @Sendable () -> Void) {
        (frames, sink) = AsyncStream.makeStream(of: FrameEnvelope.self, bufferingPolicy: .unbounded)
        self.onOverflow = onOverflow
    }

    public func onFrame(frame: FrameDto) {
        let now = Clock.ns()
        let fire = state.withLock { s -> Bool in
            s.received += 1
            s.pending += 1
            if s.pending > Self.maxQueued && !s.dropping {
                s.dropping = true
                s.dropThroughRev = frame.rev
                s.overflows += 1
                return true
            }
            return false
        }
        sink.yield(FrameEnvelope(frame: frame, recvNs: now))
        if fire { onOverflow() }
    }

    public func accept(_ env: FrameEnvelope) -> Bool {
        state.withLock { s in
            s.pending -= 1
            if s.dropping {
                if env.frame.full && env.frame.rev > s.dropThroughRev {
                    s.dropping = false
                    return true
                }
                s.discarded += 1
                return false
            }
            return true
        }
    }

    public func finish() {
        sink.finish()
    }

    public var overflows: Int { state.withLock { $0.overflows } }
    public var discarded: Int { state.withLock { $0.discarded } }
    public var received: UInt64 { state.withLock { $0.received } }
    public var pending: Int { state.withLock { $0.pending } }
}
