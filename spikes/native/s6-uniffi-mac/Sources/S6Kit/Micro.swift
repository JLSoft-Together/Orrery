@preconcurrency import OrreryFFI
import Foundation

public struct LiftResult: Sendable {
    public let rows: UInt32
    public let call: Percentiles
    public let apply: Percentiles
    public let liftApply: Percentiles
    public let buildNs: UInt64
    public let bytes: UInt64

    public var summary: String {
        String(
            format: "[s6] lift rows=%u bytes=%llu build_us=%.1f call_ms p50=%.3f p95=%.3f apply_ms p50=%.3f p95=%.3f lift+apply_ms p50=%.3f p95=%.3f p99=%.3f max=%.3f",
            rows, bytes, Double(buildNs) / 1000, call.p50, call.p95, apply.p50, apply.p95,
            liftApply.p50, liftApply.p95, liftApply.p99, liftApply.max
        )
    }
}

public struct CancelResult: Sendable {
    public let mode: String
    public let dropped: Bool
    public let cancelToEndMs: Double
    public let threw: Bool

    public var summary: String {
        String(format: "[s6] cancel mode=%@ dropped=%@ cancel_to_end_ms=%.2f threw=%@", mode, dropped ? "yes" : "no", cancelToEndMs, threw ? "yes" : "no")
    }
}

@MainActor
public enum Micro {
    public static func liftApply(rows: UInt32, iters: Int) -> LiftResult {
        let store = MonitorStore()
        let buildNs = buildFrameNs(rows: rows, iters: 200)
        var call: [Double] = []
        var apply: [Double] = []
        var both: [Double] = []
        call.reserveCapacity(iters)
        apply.reserveCapacity(iters)
        both.reserveCapacity(iters)
        for i in 0..<(iters + 20) {
            let t0 = Clock.ns()
            let frame = makeFrame(rows: rows, rev: UInt64(i + 1))
            let t1 = Clock.ns()
            store.apply(frame)
            let t2 = Clock.ns()
            guard i >= 20 else { continue }
            let c = Double(t1 - t0) / 1e6
            let a = Double(t2 - t1) / 1e6
            call.append(c)
            apply.append(a)
            both.append(Swift.max(0, c - Double(buildNs) / 1e6) + a)
        }
        return LiftResult(
            rows: rows,
            call: Percentiles(call),
            apply: Percentiles(apply),
            liftApply: Percentiles(both),
            buildNs: buildNs,
            bytes: frameFfiBytes(rows: rows)
        )
    }

    public static func cancelPlain(sleepMs: UInt64 = 2000, cancelAfterMs: UInt64 = 100) async -> CancelResult {
        let before = sleepProbe()
        let task = Task.detached { try await OrreryFFI.sleepMs(ms: sleepMs) }
        try? await Task.sleep(nanoseconds: cancelAfterMs * 1_000_000)
        let tc = Clock.ns()
        task.cancel()
        var dropped = false
        let deadline = tc + (sleepMs + 1000) * 1_000_000
        while Clock.ns() < deadline {
            let p = sleepProbe()
            if p.dropped > before.dropped { dropped = true; break }
            if p.completed > before.completed { break }
            try? await Task.sleep(nanoseconds: 1_000_000)
        }
        let threw: Bool
        do { _ = try await task.value; threw = false } catch { threw = true }
        let endNs = dropped ? sleepProbe().lastDropNs : Clock.ns()
        return CancelResult(mode: "plain", dropped: dropped, cancelToEndMs: Double(endNs &- tc) / 1e6, threw: threw)
    }

    public static func cancelToken(sleepMs: UInt64 = 2000, cancelAfterMs: UInt64 = 100) async -> CancelResult {
        let token = CancelToken()
        let task = Task.detached {
            try await withTaskCancellationHandler {
                try await sleepWithToken(ms: sleepMs, token: token)
            } onCancel: {
                token.cancel()
            }
        }
        try? await Task.sleep(nanoseconds: cancelAfterMs * 1_000_000)
        let tc = Clock.ns()
        task.cancel()
        let threw: Bool
        do { _ = try await task.value; threw = false } catch { threw = true }
        let te = Clock.ns()
        return CancelResult(mode: "token", dropped: threw, cancelToEndMs: Double(te - tc) / 1e6, threw: threw)
    }
}
