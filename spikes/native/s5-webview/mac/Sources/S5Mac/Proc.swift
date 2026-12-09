import Darwin
import Foundation

enum Proc {
    static func footprint(_ pid: pid_t) -> UInt64? {
        var info = rusage_info_v4()
        let r = withUnsafeMutablePointer(to: &info) { p in
            p.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { proc_pid_rusage(pid, RUSAGE_INFO_V4, $0) }
        }
        return r == 0 ? info.ri_phys_footprint : nil
    }

    static func cpuSeconds(_ pid: pid_t) -> Double? {
        var info = rusage_info_v4()
        let r = withUnsafeMutablePointer(to: &info) { p in
            p.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { proc_pid_rusage(pid, RUSAGE_INFO_V4, $0) }
        }
        guard r == 0 else { return nil }
        var tb = mach_timebase_info_data_t()
        mach_timebase_info(&tb)
        let ticks = info.ri_user_time + info.ri_system_time
        return Double(ticks) * Double(tb.numer) / Double(tb.denom) / 1e9
    }

    static func allPids() -> [pid_t] {
        let n = proc_listallpids(nil, 0)
        guard n > 0 else { return [] }
        var buf = [pid_t](repeating: 0, count: Int(n) + 64)
        let got = proc_listallpids(&buf, Int32(buf.count * MemoryLayout<pid_t>.size))
        return Array(buf.prefix(Int(max(got, 0)))).filter { $0 > 0 }
    }

    static func responsible(_ pid: pid_t) -> pid_t? {
        typealias Fn = @convention(c) (pid_t) -> pid_t
        guard let sym = dlsym(UnsafeMutableRawPointer(bitPattern: -2), "responsibility_get_pid_responsible_for_pid") else { return nil }
        let fn = unsafeBitCast(sym, to: Fn.self)
        let r = fn(pid)
        return r > 0 ? r : nil
    }

    static func name(_ pid: pid_t) -> String {
        var buf = [CChar](repeating: 0, count: 256)
        proc_name(pid, &buf, UInt32(buf.count))
        return String(cString: buf)
    }

    nonisolated(unsafe) static var baseline: Set<pid_t> = []

    static func isWebKitHelper(_ pid: pid_t) -> Bool {
        name(pid).hasPrefix("com.apple.WebKit")
    }

    static func captureBaseline() {
        baseline = Set(allPids().filter(isWebKitHelper))
    }

    static func children() -> [pid_t] {
        let tag = responsible(getpid()) ?? getpid()
        return allPids().filter { isWebKitHelper($0) && !baseline.contains($0) && responsible($0) == tag }
    }

    static func appBytes() -> UInt64 {
        footprint(getpid()) ?? 0
    }

    static func webBytes() -> UInt64 {
        children().reduce(0) { $0 + (footprint($1) ?? 0) }
    }

    static func totalBytes() -> UInt64 {
        appBytes() + webBytes()
    }

    static func cpuSnapshot() -> (app: Double, web: Double, at: Double) {
        let app = cpuSeconds(getpid()) ?? 0
        let web = children().reduce(0.0) { $0 + (cpuSeconds($1) ?? 0) }
        return (app, web, monotonic())
    }

    static func cpuPercent(from a: (app: Double, web: Double, at: Double), to b: (app: Double, web: Double, at: Double)) -> (app: Double, web: Double) {
        let dt = max(b.at - a.at, 1e-6)
        return (max(b.app - a.app, 0) / dt * 100, max(b.web - a.web, 0) / dt * 100)
    }

    static func monotonic() -> Double {
        var tb = mach_timebase_info_data_t()
        mach_timebase_info(&tb)
        return Double(mach_absolute_time()) * Double(tb.numer) / Double(tb.denom) / 1e9
    }
}

func mb(_ bytes: UInt64) -> Double {
    Double(bytes) / 1_048_576
}
