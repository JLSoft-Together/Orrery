import Foundation

public enum Format {
    nonisolated(unsafe) private static let isoFrac: ISO8601DateFormatter = {
        let f = ISO8601DateFormatter()
        f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        return f
    }()
    nonisolated(unsafe) private static let isoPlain = ISO8601DateFormatter()
    private static let lock = NSLock()

    public static func date(_ iso: String?) -> Date? {
        guard let iso else { return nil }
        if let t = ISOFast.seconds(iso) { return Date(timeIntervalSince1970: t) }
        lock.lock()
        defer { lock.unlock() }
        return isoFrac.date(from: iso) ?? isoPlain.date(from: iso)
    }

    public static func age(_ iso: String?, now: Date = Date()) -> String {
        guard let d = date(iso) else { return "" }
        return age(d, now: now)
    }

    public static func age(_ d: Date, now: Date = Date()) -> String {
        let s = max(0, Int(now.timeIntervalSince(d)))
        if s < 60 { return "\(s)s" }
        if s < 3600 { return "\(s / 60)m" }
        if s < 86_400 { return "\(s / 3600)h" }
        return "\(s / 86_400)d"
    }

    public static func until(_ iso: String?, now: Date = Date()) -> String {
        guard let d = date(iso) else { return "" }
        let s = max(0, Int(d.timeIntervalSince(now)))
        return "\(s / 3600)h \(String(format: "%02d", (s % 3600) / 60))m"
    }

    public static func duration(_ seconds: TimeInterval) -> String {
        let s = max(0, Int(seconds.rounded()))
        if s < 60 { return "\(s)s" }
        if s < 3600 { return s % 60 == 0 ? "\(s / 60)m" : "\(s / 60)m \(s % 60)s" }
        return "\(s / 3600)h \(String(format: "%02d", (s % 3600) / 60))m"
    }

    public static func tokens(_ n: Int) -> String {
        let v = Double(n)
        if n >= 1_000_000 { return String(format: v >= 10_000_000 ? "%.0fM" : "%.1fM", v / 1_000_000) }
        if n >= 1_000 { return String(format: v >= 10_000 ? "%.0fk" : "%.1fk", v / 1_000) }
        return "\(n)"
    }

    public static func clock(_ iso: String?) -> String {
        guard let d = date(iso) else { return "" }
        return clock(d)
    }

    public static func clock(_ d: Date) -> String {
        let c = Calendar.current.dateComponents([.hour, .minute], from: d)
        return String(format: "%02d:%02d", c.hour ?? 0, c.minute ?? 0)
    }

    public static func shortModel(_ model: String?) -> String? {
        guard let model, !model.isEmpty else { return nil }
        let lower = model.lowercased()
        for family in ["opus", "sonnet", "haiku", "fable"] where lower.contains(family) { return family }
        if lower.hasPrefix("claude-") { return String(lower.dropFirst(7)) }
        return lower
    }

    public static func lastPathComponent(_ path: String?) -> String? {
        guard let path, !path.isEmpty else { return nil }
        let parts = path.split(whereSeparator: { $0 == "/" || $0 == "\\" })
        return parts.last.map(String.init)
    }
}
