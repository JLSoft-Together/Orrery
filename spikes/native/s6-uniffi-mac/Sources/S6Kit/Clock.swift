import Darwin

public enum Clock {
    @inline(__always)
    public static func ns() -> UInt64 {
        clock_gettime_nsec_np(CLOCK_UPTIME_RAW)
    }
}
