import Foundation

public enum WebURL {
    public static let maxLength = 2048

    public static func normalize(_ raw: String) -> URL? {
        let t = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !t.isEmpty, t.count <= maxLength, !t.contains(where: \.isWhitespace) else { return nil }
        let text: String
        if t.contains("://") {
            text = t
        } else if let host = hostPart(t), looksLikeHost(t) {
            text = (isLocal(host) ? "http://" : "https://") + t
        } else {
            return nil
        }
        guard let c = URLComponents(string: text), let url = c.url, isOpenable(url) else { return nil }
        if c.user != nil || c.password != nil { return nil }
        if let port = c.port, !(1...65535).contains(port) { return nil }
        return url
    }

    public static func isOpenable(_ url: URL) -> Bool {
        guard let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https" else { return false }
        guard url.user == nil, url.password == nil else { return false }
        return !(url.host ?? "").isEmpty
    }

    private static func hostPart(_ t: String) -> String? {
        var authority = t
        if let i = authority.firstIndex(where: { "/?#".contains($0) }) { authority = String(authority[..<i]) }
        if let colon = authority.lastIndex(of: ":") { authority = String(authority[..<colon]) }
        return authority.isEmpty ? nil : authority.lowercased()
    }

    private static func isLocal(_ host: String) -> Bool {
        if host == "localhost" || host.hasSuffix(".localhost") { return true }
        let parts = host.split(separator: ".")
        return parts.count == 4 && parts.first == "127" && parts.allSatisfy { UInt8($0) != nil }
    }

    private static func looksLikeHost(_ t: String) -> Bool {
        guard let first = t.first, first != ":" else { return false }
        var authority = t
        if let i = authority.firstIndex(where: { "/?#".contains($0) }) { authority = String(authority[..<i]) }
        if authority.contains("@") { return false }
        var host = authority
        if let colon = authority.lastIndex(of: ":") {
            let port = authority[authority.index(after: colon)...]
            guard !port.isEmpty, port.allSatisfy(\.isASCII), port.allSatisfy(\.isNumber) else { return false }
            host = String(authority[..<colon])
        }
        let lower = host.lowercased()
        guard !lower.isEmpty else { return false }
        if lower == "localhost" { return true }
        return lower.contains(".") && !lower.hasPrefix(".") && !lower.hasSuffix(".")
    }
}
