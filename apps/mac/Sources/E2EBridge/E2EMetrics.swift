import CoreVideo
import Darwin
import Foundation
import OrreryBridge
import Synchronization

public struct E2EFrameStats: Sendable, Equatable {
    public var n = 0
    public var p50 = 0.0
    public var p95 = 0.0
    public var p99 = 0.0
    public var max = 0.0

    public static func compute(_ durations: [Double]) -> E2EFrameStats {
        guard !durations.isEmpty else { return E2EFrameStats() }
        let s = durations.sorted()
        func pct(_ p: Double) -> Double {
            let i = Int((Double(s.count) * p).rounded(.up)) - 1
            return s[Swift.max(0, Swift.min(s.count - 1, i))]
        }
        return E2EFrameStats(n: s.count, p50: pct(0.5), p95: pct(0.95), p99: pct(0.99), max: s[s.count - 1])
    }

    public var json: JSONValue {
        .obj(["n": .number(Double(n)), "p50": .number(p50), "p95": .number(p95), "p99": .number(p99), "max": .number(max)])
    }
}

public struct E2EProcSample: Sendable, Equatable {
    public var rssPrivate: UInt64
    public var cpuSeconds: Double
    public var threads: Int
    public var handles: Int
}

public enum E2EProc {
    static let timebase: (numer: UInt32, denom: UInt32) = {
        var tb = mach_timebase_info_data_t()
        mach_timebase_info(&tb)
        return (tb.numer, tb.denom)
    }()

    public static func sample(pid: Int32 = getpid()) -> E2EProcSample {
        var info = rusage_info_v4()
        let rc = withUnsafeMutablePointer(to: &info) { p in
            p.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { proc_pid_rusage(pid, RUSAGE_INFO_V4, $0) }
        }
        var rss: UInt64 = 0
        var cpu = 0.0
        if rc == 0 {
            rss = info.ri_phys_footprint
            let ticks = info.ri_user_time &+ info.ri_system_time
            cpu = Double(ticks) * Double(timebase.numer) / Double(timebase.denom) / 1e9
        }
        var task = proc_taskinfo()
        let tsz = proc_pidinfo(pid, PROC_PIDTASKINFO, 0, &task, Int32(MemoryLayout<proc_taskinfo>.size))
        let threads = tsz > 0 ? Int(task.pti_threadnum) : 0
        let fdBytes = proc_pidinfo(pid, PROC_PIDLISTFDS, 0, nil, 0)
        let handles = fdBytes > 0 ? Int(fdBytes) / MemoryLayout<proc_fdinfo>.size : 0
        return E2EProcSample(rssPrivate: rss, cpuSeconds: cpu, threads: threads, handles: handles)
    }

    public static func cpuPercent(samples: [(t: Double, cpu: Double)], now: (t: Double, cpu: Double), windowMs: Int) -> Double {
        let from = now.t - Double(windowMs) / 1000
        guard let base = samples.first(where: { $0.t >= from }) ?? samples.last else { return 0 }
        let dt = now.t - base.t
        return dt <= 0 ? 0 : max(0, (now.cpu - base.cpu) / dt * 100)
    }
}

public final class E2EFrameClock: Sendable {
    private struct State {
        var last: UInt64 = 0
        var frames: [(t: Double, ms: Double)] = []
        var seq: UInt64 = 0
        var lastEmit = 0.0
    }

    nonisolated(unsafe) private var linkRef: CVDisplayLink?
    private let state = Mutex(State())
    private let onFrame: @Sendable (UInt64, UInt64) -> Void
    static let keep = 8192

    public init(onFrame: @escaping @Sendable (UInt64, UInt64) -> Void = { _, _ in }) {
        self.onFrame = onFrame
    }

    public static func now() -> Double { ProcessInfo.processInfo.systemUptime }

    public func record(durationMs: Double, at t: Double = E2EFrameClock.now()) {
        let emit: (UInt64, UInt64)? = state.withLock { s in
            s.frames.append((t, durationMs))
            if s.frames.count > Self.keep { s.frames.removeFirst(s.frames.count - Self.keep) }
            s.seq += 1
            guard t - s.lastEmit >= 0.05 else { return nil }
            s.lastEmit = t
            return (s.seq, UInt64(t * 1000))
        }
        if let emit { onFrame(emit.0, emit.1) }
    }

    public func stats(windowMs: Int, at t: Double = E2EFrameClock.now()) -> E2EFrameStats {
        let from = t - Double(windowMs) / 1000
        let ms = state.withLock { $0.frames.filter { $0.t >= from }.map(\.ms) }
        return E2EFrameStats.compute(ms)
    }

    public func start() {
        var link: CVDisplayLink?
        guard CVDisplayLinkCreateWithActiveCGDisplays(&link) == kCVReturnSuccess, let link else { return }
        CVDisplayLinkSetOutputHandler(link) { [weak self] _, _, out, _, _ in
            guard let self else { return kCVReturnSuccess }
            let host = out.pointee.hostTime
            let prev = self.state.withLock { s -> UInt64 in
                let p = s.last
                s.last = host
                return p
            }
            if prev != 0, host > prev {
                let ns = Double(host - prev) * Double(E2EProc.timebase.numer) / Double(E2EProc.timebase.denom)
                self.record(durationMs: ns / 1e6)
            }
            return kCVReturnSuccess
        }
        CVDisplayLinkStart(link)
        linkRef = link
    }

    public func stop() {
        if let l = linkRef { CVDisplayLinkStop(l) }
        linkRef = nil
    }
}

public final class E2EMetrics: Sendable {
    private let cpuSamples = Mutex<[(t: Double, cpu: Double)]>([])
    public let clock: E2EFrameClock
    private let probe: @Sendable () -> E2EProcSample

    public init(clock: E2EFrameClock, probe: @escaping @Sendable () -> E2EProcSample = { E2EProc.sample() }) {
        self.clock = clock
        self.probe = probe
        prime()
    }

    public func prime() {
        let p = probe()
        cpuSamples.withLock { $0.append((E2EFrameClock.now(), p.cpuSeconds)) }
    }

    public func read(windowMs: Int?) -> [String: Double] {
        let w = windowMs ?? 1000
        let p = probe()
        let now = (t: E2EFrameClock.now(), cpu: p.cpuSeconds)
        let cpu = cpuSamples.withLock { s -> Double in
            let v = E2EProc.cpuPercent(samples: s, now: now, windowMs: w)
            s.append(now)
            if s.count > 512 { s.removeFirst(s.count - 512) }
            return v
        }
        let f = clock.stats(windowMs: w)
        return ["rssPrivate": Double(p.rssPrivate), "cpu": cpu, "threads": Double(p.threads), "handles": Double(p.handles), "frames.n": Double(f.n), "frames.p50": f.p50, "frames.p95": f.p95, "frames.p99": f.p99, "frames.max": f.max]
    }
}
