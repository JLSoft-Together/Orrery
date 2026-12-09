import Foundation
import Darwin

public func nowNs() -> UInt64 { DispatchTime.now().uptimeNanoseconds }

public struct Samples {
    public var values: [Double] = []
    public init() {}
    public mutating func add(_ v: Double) { values.append(v) }
    public var count: Int { values.count }
    public func percentile(_ p: Double) -> Double {
        guard !values.isEmpty else { return 0 }
        let s = values.sorted()
        let i = min(s.count - 1, Int((p / 100.0) * Double(s.count - 1) + 0.5))
        return s[i]
    }
    public var mean: Double { values.isEmpty ? 0 : values.reduce(0, +) / Double(values.count) }
    public var max: Double { values.max() ?? 0 }
    public func line(_ unit: String) -> String {
        String(format: "n=%d mean=%.4f p50=%.4f p95=%.4f p99=%.4f max=%.4f %@", count, mean, percentile(50), percentile(95), percentile(99), max, unit)
    }
}

public func residentMiB() -> Double {
    var info = mach_task_basic_info()
    var count = mach_msg_type_number_t(MemoryLayout<mach_task_basic_info>.size / MemoryLayout<natural_t>.size)
    let kr = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
            task_info(mach_task_self_, task_flavor_t(MACH_TASK_BASIC_INFO), $0, &count)
        }
    }
    return kr == KERN_SUCCESS ? Double(info.resident_size) / 1048576.0 : 0
}

public func physFootprintMiB() -> Double {
    var info = task_vm_info_data_t()
    var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<natural_t>.size)
    let kr = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
            task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
        }
    }
    return kr == KERN_SUCCESS ? Double(info.phys_footprint) / 1048576.0 : 0
}

public func cpuSeconds() -> Double {
    var ru = rusage()
    getrusage(RUSAGE_SELF, &ru)
    let u = Double(ru.ru_utime.tv_sec) + Double(ru.ru_utime.tv_usec) / 1e6
    let s = Double(ru.ru_stime.tv_sec) + Double(ru.ru_stime.tv_usec) / 1e6
    return u + s
}
