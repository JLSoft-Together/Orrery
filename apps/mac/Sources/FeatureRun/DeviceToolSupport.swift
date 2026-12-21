import Foundation
import OrreryBridge
import OrreryUI

enum ToolLoad<T> {
    case idle, loading
    case ready(T)
    case failed(String)

    var value: T? {
        if case .ready(let v) = self { return v }
        return nil
    }

    var isLoading: Bool {
        if case .loading = self { return true }
        return false
    }

    var error: String? {
        if case .failed(let e) = self { return e }
        return nil
    }
}

struct ToolFail: Error, Equatable {
    var text: String
}

enum DeviceToolText {
    static let extra: Set<String> = [
        "permission", "not-found", "not-dir", "exists", "too-large", "not-debuggable", "busy", "no-db",
        "changed", "no-original", "gone", "not-sqlite", "pull-failed", "no-launcher",
        "bad-archive", "unsafe-archive", "pkg-mismatch", "empty",
    ]
    static let withDetail: Set<String> = ["sql-rejected", "sql-error", "write-failed", "partial", "failed", "clear-failed", "record-failed"]

    static func message(code: String?, detail: String?) -> String {
        guard let code, !code.isEmpty else { return detail ?? L.s("devices.error.denied") }
        if extra.contains(code) || withDetail.contains(code) {
            let base = L.s("devtools.error.\(code)")
            guard withDetail.contains(code), let detail, !detail.isEmpty else { return base }
            return "\(base) \(detail)"
        }
        return DevErrorText.message(code: code, detail: detail)
    }

    static func isCancelled(_ r: Result<JSONValue, ChannelError>) -> Bool {
        if case .success(let v) = r { return v["ok"]?.bool != true && v["error"]?.string == "cancelled" }
        return false
    }

    static func channel(_ e: ChannelError) -> String {
        e.detail.isEmpty ? L.s(e.key) : e.detail
    }
}

enum DeviceToolCall {
    static func outcome(_ r: Result<JSONValue, ChannelError>) -> Result<JSONValue, ToolFail> {
        switch r {
        case .failure(let e):
            return .failure(ToolFail(text: DeviceToolText.channel(e)))
        case .success(let v):
            if v.object != nil, v["ok"]?.bool != true {
                return .failure(ToolFail(text: DeviceToolText.message(code: v.opt("error"), detail: v.opt("detail"))))
            }
            return .success(v)
        }
    }
}

enum PkgRule {
    static func isValid(_ s: String) -> Bool {
        guard s.count <= 255, s.contains(".") else { return false }
        return s.split(separator: ".", omittingEmptySubsequences: false).allSatisfy { part in
            guard let f = part.first, f.isASCII, f.isLetter else { return false }
            return part.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "_") }
        }
    }

    static let key = "ccm.devtools.pkg"

    static func remembered(_ d: UserDefaults) -> String { d.string(forKey: key) ?? "" }

    static func remember(_ pkg: String, _ d: UserDefaults) {
        if isValid(pkg) { d.set(pkg, forKey: key) }
    }
}

enum ToolFormat {
    static func bytes(_ n: Double?) -> String {
        guard let n, n.isFinite, n >= 0 else { return "-" }
        return ByteCountFormatter.string(fromByteCount: Int64(n), countStyle: .file)
    }

    static func kb(_ n: Double?) -> String {
        guard let n, n.isFinite, n >= 0 else { return "-" }
        return ByteCountFormatter.string(fromByteCount: Int64(n * 1024), countStyle: .memory)
    }

    static func time(_ ms: Double) -> String {
        Date(timeIntervalSince1970: ms / 1000).formatted(date: .numeric, time: .standard)
    }

    static func millis(_ n: Double?) -> String {
        guard let n, n.isFinite else { return "-" }
        return n >= 100 ? "\(Int(n.rounded())) ms" : String(format: "%.1f ms", n)
    }
}

enum ToolInt {
    static func safe(_ n: Double) -> Int {
        if n.isNaN { return 0 }
        if n >= Double(Int.max) { return Int.max }
        if n <= Double(Int.min) { return Int.min }
        return Int(n)
    }

    static func count(_ n: Double) -> Int { max(0, safe(n)) }
}

enum PrefMask {
    static let pattern = try? NSRegularExpression(pattern: "token|secret|password|key|auth", options: .caseInsensitive)

    static func isSensitive(_ key: String) -> Bool {
        guard let pattern else { return true }
        return pattern.firstMatch(in: key, range: NSRange(key.startIndex..., in: key)) != nil
    }
}
