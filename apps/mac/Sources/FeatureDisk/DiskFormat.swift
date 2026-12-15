import Foundation

public enum DiskFormat {
    private static let units = ["B", "KB", "MB", "GB", "TB", "PB"]

    private static func group(_ int: String) -> String {
        var out = ""
        let chars = Array(int)
        for (i, c) in chars.enumerated() {
            if i > 0 && (chars.count - i) % 3 == 0 { out.append(",") }
            out.append(c)
        }
        return out
    }

    public static func size(_ bytes: Double?) -> String {
        guard let bytes, bytes.isFinite, bytes >= 0 else { return "-" }
        if bytes < 1024 { return "\(Int(bytes.rounded())) B" }
        var v = bytes
        var u = 0
        while v >= 1024 && u < units.count - 1 {
            v /= 1024
            u += 1
        }
        let digits = v >= 100 ? 0 : v >= 10 ? 1 : 2
        let fixed = String(format: "%.\(digits)f", v)
        let parts = fixed.split(separator: ".", maxSplits: 1).map(String.init)
        let int = parts[0]
        var frac = parts.count > 1 ? parts[1] : ""
        while frac.hasSuffix("0") { frac.removeLast() }
        let num = frac.isEmpty ? group(int) : "\(group(int)).\(frac)"
        return "\(num) \(units[u])"
    }

    public static func duration(ms: Double) -> String {
        let s = Int(max((ms / 1000).rounded(.down), 0))
        let (h, m, r) = (s / 3600, (s % 3600) / 60, s % 60)
        return h > 0 ? String(format: "%d:%02d:%02d", h, m, r) : String(format: "%d:%02d", m, r)
    }

    public static func percent(_ part: Double, of whole: Double) -> Double {
        guard whole > 0, part > 0 else { return 0 }
        return min(part / whole * 100, 100)
    }

    public static func percentText(_ part: Double, of whole: Double) -> String {
        let p = percent(part, of: whole)
        if p == 0 { return "0%" }
        if p < 0.1 { return "<0.1%" }
        if p < 10 { return String(format: "%.1f%%", p) }
        return "\(Int(p.rounded()))%"
    }
}

public enum DiskGroup: String, Sendable, CaseIterable {
    case dir, media, code, archive, doc, app, other

    private static let extensions: [(DiskGroup, Set<String>)] = [
        (.media, Set("png jpg jpeg gif webp bmp svg ico heic mp4 mkv mov avi webm mp3 wav flac aac ogg m4a psd raw".split(separator: " ").map(String.init))),
        (.code, Set("ts tsx js jsx mjs cjs vue py rs go java kt kts swift c cc cpp h hpp cs rb php dart json yml yaml toml xml html css scss sh bat ps1 gradle lock map".split(separator: " ").map(String.init))),
        (.archive, Set("zip rar 7z tar gz tgz bz2 xz iso img dmg vhd vhdx vmdk cab apk aab ipa".split(separator: " ").map(String.init))),
        (.doc, Set("pdf doc docx xls xlsx ppt pptx txt md rtf csv epub log".split(separator: " ").map(String.init))),
        (.app, Set("exe dll msi sys so dylib bin node pak dat db sqlite jar class o obj pdb".split(separator: " ").map(String.init))),
    ]

    private static func fromKind(_ kind: String) -> DiskGroup? {
        switch kind {
        case "media", "image", "video", "audio": .media
        case "code", "source": .code
        case "archive": .archive
        case "doc", "document": .doc
        case "app", "binary", "system": .app
        default: nil
        }
    }

    public static func of(dir: Bool, name: String, kind: String?) -> DiskGroup {
        if dir { return .dir }
        if let kind, let g = fromKind(kind.lowercased()) { return g }
        guard let dot = name.lastIndex(of: "."), dot != name.startIndex else { return .other }
        let ext = name[name.index(after: dot)...].lowercased()
        return extensions.first { $0.1.contains(ext) }?.0 ?? .other
    }
}

public struct Crumb: Sendable, Equatable, Identifiable {
    public var label: String
    public var path: String
    public var id: String { path }
}

public enum DiskPath {
    private static func trimSeps(_ p: String) -> String {
        var s = Substring(p)
        while let last = s.last, last == "/" || last == "\\" { s.removeLast() }
        return String(s)
    }

    private static func isDrive(_ s: String) -> Bool {
        let c = Array(s)
        return c.count == 2 && c[0].isASCII && c[0].isLetter && c[1] == ":"
    }

    public static func parent(_ path: String) -> String? {
        let t = trimSeps(path)
        guard let i = t.lastIndex(where: { $0 == "/" || $0 == "\\" }) else { return nil }
        if i == t.startIndex { return "/" }
        let head = String(t[..<i])
        return isDrive(head) ? head + "\\" : head
    }

    public static func breadcrumbs(_ path: String) -> [Crumb] {
        guard !path.isEmpty else { return [] }
        let chars = Array(path)
        let win = path.contains("\\") || (chars.count > 1 && chars[1] == ":" && chars[0].isASCII && chars[0].isLetter)
        var out: [Crumb] = []
        var acc = ""
        let parts = path.split(whereSeparator: { $0 == "/" || $0 == "\\" }).map(String.init)
        for (i, p) in parts.enumerated() {
            if win && i == 0 {
                acc = p + "\\"
            } else if win {
                var base = acc
                while base.hasSuffix("\\") { base.removeLast() }
                acc = base + "\\" + p
            } else {
                acc = acc + "/" + p
            }
            out.append(Crumb(label: p, path: acc))
        }
        if !win { out.insert(Crumb(label: "/", path: "/"), at: 0) }
        return out
    }

    public static func isUnder(_ path: String, root: String) -> Bool {
        let a = trimSeps(path).lowercased()
        let b = trimSeps(root).lowercased()
        return a == b || a.hasPrefix(b + "\\") || a.hasPrefix(b + "/")
    }
}
