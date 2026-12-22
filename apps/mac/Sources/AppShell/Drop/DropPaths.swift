import Foundation

public enum DropPaths {
    public static let maxFiles = 200

    public static func extract(_ urls: [URL]) -> [String] {
        var seen = Set<String>()
        var out: [String] = []
        for url in urls where url.isFileURL {
            let path = url.standardizedFileURL.path
            guard !path.isEmpty, !path.unicodeScalars.contains(where: CharacterSet.controlCharacters.contains), seen.insert(path).inserted else { continue }
            out.append(path)
            if out.count == maxFiles { break }
        }
        return out
    }

    public static func quote(_ path: String) -> String {
        if path.range(of: "^[A-Za-z0-9_@%+=:,./-]+$", options: .regularExpression) != nil { return path }
        return "'" + path.replacingOccurrences(of: "'", with: "'\\''") + "'"
    }

    public static func text(_ paths: [String]) -> String {
        paths.map(quote).joined(separator: " ")
    }
}
