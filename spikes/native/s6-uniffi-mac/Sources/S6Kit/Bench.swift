@preconcurrency import OrreryFFI
import Foundation

public struct ScenarioSpec: Sendable {
    public var label: String
    public var eventsPerSec: UInt32
    public var seconds: Double
    public var hidden = false
    public var heartbeat = true
    public var measureBytes = false
    public var warmupSeconds = 1.0

    public init(label: String, eventsPerSec: UInt32, seconds: Double) {
        self.label = label
        self.eventsPerSec = eventsPerSec
        self.seconds = seconds
    }
}

public struct ScenarioResult: Sendable {
    public let spec: ScenarioSpec
    public let wallS: Double
    public let cpuPct: Double
    public let frames: Int
    public let events: UInt64
    public let fps: Double
    public let total: Percentiles
    public let apply: Percentiles
    public let mainLate: Percentiles
    public let over33: Int
    public let over50: Int
    public let ffiBytesPerSec: Double
    public let footprintStartMB: Double
    public let footprintEndMB: Double
    public let footprintMaxMB: Double
    public let footprintSlopeMBPerMin: Double
    public let overflows: Int
    public let gaps: Int
    public let heavy: Bool
    public let samples: [FrameSample]

    public var summary: String {
        String(
            format: "[s6] %@ rate=%u wall=%.1fs cpu=%.2f%% frames=%d fps=%.1f total_ms p50=%.2f p95=%.2f p99=%.2f max=%.2f apply_ms p95=%.3f max=%.3f main_late_ms p99=%.2f max=%.2f over33=%d over50=%d bytes_s=%.0f rss_mb start=%.1f end=%.1f max=%.1f slope=%.3f/min overflows=%d gaps=%d heavy=%@",
            spec.label, spec.eventsPerSec, wallS, cpuPct, frames, fps, total.p50, total.p95, total.p99, total.max,
            apply.p95, apply.max, mainLate.p99, mainLate.max, over33, over50, ffiBytesPerSec,
            footprintStartMB, footprintEndMB, footprintMaxMB, footprintSlopeMBPerMin, overflows, gaps, heavy ? "yes" : "no"
        )
    }
}

@MainActor
public enum Bench {
    public static func config(eventsPerSec: UInt32) -> PumpConfig {
        var c = defaultConfig()
        c.eventsPerSec = eventsPerSec
        return c
    }

    public static func runPush(_ spec: ScenarioSpec) async throws -> ScenarioResult {
        let runner = try StreamRunner(config: config(eventsPerSec: spec.eventsPerSec))
        runner.vm.measureBytes(on: spec.measureBytes)
        if spec.hidden { runner.vm.setVisible(visible: false) }
        let beat = Heartbeat()
        try runner.start()
        try await Task.sleep(nanoseconds: UInt64(spec.warmupSeconds * 1e9))
        runner.resetSamples()
        if spec.heartbeat { beat.start() }
        let stats0 = runner.vm.stats()
        let cpu0 = ProcessMetrics.cpuTimeNs()
        let t0 = Clock.ns()
        let fpStart = ProcessMetrics.footprintBytes()
        var fp: [(Double, Double)] = [(0, Double(fpStart))]
        let end = t0 + UInt64(spec.seconds * 1e9)
        while Clock.ns() < end {
            let left = end - Clock.ns()
            try await Task.sleep(nanoseconds: Swift.min(left, 1_000_000_000))
            fp.append((Double(Clock.ns() - t0) / 1e9, Double(ProcessMetrics.footprintBytes())))
        }
        let cpu1 = ProcessMetrics.cpuTimeNs()
        let t1 = Clock.ns()
        let stats1 = runner.vm.stats()
        beat.stop()
        let samples = runner.samples
        let late = beat.lateMs
        let overflows = runner.bridge.overflows
        let gaps = runner.store.gaps
        await runner.stop()
        let wall = Double(t1 - t0) / 1e9
        let totals = samples.map(\.totalMs)
        let mb = 1024.0 * 1024.0
        return ScenarioResult(
            spec: spec,
            wallS: wall,
            cpuPct: Double(cpu1 - cpu0) / Double(t1 - t0) * 100,
            frames: samples.count,
            events: stats1.events - stats0.events,
            fps: Double(samples.count) / wall,
            total: Percentiles(totals),
            apply: Percentiles(samples.map(\.applyMs)),
            mainLate: Percentiles(late),
            over33: totals.filter { $0 > 33 }.count,
            over50: totals.filter { $0 > 50 }.count,
            ffiBytesPerSec: Double(stats1.ffiBytes - stats0.ffiBytes) / wall,
            footprintStartMB: Double(fpStart) / mb,
            footprintEndMB: (fp.last?.1 ?? 0) / mb,
            footprintMaxMB: (fp.map(\.1).max() ?? 0) / mb,
            footprintSlopeMBPerMin: slope(fp.filter { $0.0 >= wall / 2 }) * 60 / mb,
            overflows: overflows,
            gaps: gaps,
            heavy: stats1.heavy,
            samples: samples
        )
    }

    nonisolated static func slope(_ pts: [(Double, Double)]) -> Double {
        guard pts.count > 1 else { return 0 }
        let n = Double(pts.count)
        let mx = pts.map(\.0).reduce(0, +) / n
        let my = pts.map(\.1).reduce(0, +) / n
        let num = pts.map { ($0.0 - mx) * ($0.1 - my) }.reduce(0, +)
        let den = pts.map { ($0.0 - mx) * ($0.0 - mx) }.reduce(0, +)
        return den == 0 ? 0 : num / den
    }

    nonisolated public static func csvHeader() -> String {
        "scenario,seq,rev,full,upserted,agents,events,emit_to_recv_us,recv_to_apply_us,apply_us,total_us\n"
    }

    nonisolated public static func csvRows(_ r: ScenarioResult) -> String {
        var out = ""
        out.reserveCapacity(r.samples.count * 64)
        for s in r.samples {
            let e2r = Double(s.recvNs &- s.emitNs) / 1000
            let r2a = Double(s.applyStartNs &- s.recvNs) / 1000
            let ap = Double(s.applyEndNs &- s.applyStartNs) / 1000
            let tot = Double(s.applyEndNs &- s.emitNs) / 1000
            out += "\(r.spec.label),\(s.seq),\(s.rev),\(s.full ? 1 : 0),\(s.upserted),\(s.agents),\(s.events),"
            out += String(format: "%.1f,%.1f,%.1f,%.1f\n", e2r, r2a, ap, tot)
        }
        return out
    }
}
