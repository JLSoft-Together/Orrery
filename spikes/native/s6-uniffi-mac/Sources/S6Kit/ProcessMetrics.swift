import Darwin

public enum ProcessMetrics {
    public static func cpuTimeNs() -> UInt64 {
        var u = rusage()
        guard getrusage(RUSAGE_SELF, &u) == 0 else { return 0 }
        let user = UInt64(u.ru_utime.tv_sec) * 1_000_000_000 + UInt64(u.ru_utime.tv_usec) * 1_000
        let sys = UInt64(u.ru_stime.tv_sec) * 1_000_000_000 + UInt64(u.ru_stime.tv_usec) * 1_000
        return user + sys
    }

    public static func footprintBytes() -> UInt64 {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
        let kr = withUnsafeMutablePointer(to: &info) { ptr in
            ptr.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        return kr == KERN_SUCCESS ? info.phys_footprint : 0
    }
}

public struct Percentiles: Sendable {
    public let p50: Double
    public let p95: Double
    public let p99: Double
    public let max: Double
    public let count: Int

    public init(_ values: [Double]) {
        let s = values.sorted()
        count = s.count
        func at(_ q: Double) -> Double {
            guard !s.isEmpty else { return 0 }
            let i = Swift.min(s.count - 1, Int((Double(s.count - 1) * q).rounded()))
            return s[i]
        }
        p50 = at(0.50)
        p95 = at(0.95)
        p99 = at(0.99)
        max = s.last ?? 0
    }
}
