import Foundation
import OrreryBridge

public enum DiffMask {
    static let hidden = "••••"
    static let shapes = ["AIza", "xox"]

    public static func line(_ text: String, _ mask: (String) -> String) -> String {
        let out = mask(text)
        return shapes.contains(where: out.contains) ? ShareMask.text(out) : out
    }

    public static func lines(_ lines: [String], _ mask: (String) -> String) -> [String] {
        var inKey = false
        return lines.map { text in
            if text.contains("-----BEGIN"), text.contains("PRIVATE KEY-----") {
                inKey = !text.contains("-----END")
                return String(text.prefix(1)) + hidden
            }
            if inKey {
                if text.contains("-----END") { inKey = false }
                return String(text.prefix(1)) + hidden
            }
            if text.hasPrefix("@@") { inKey = false }
            return line(text, mask)
        }
    }

    public static func patch(_ text: String, _ mask: (String) -> String) -> String {
        lines(text.components(separatedBy: "\n"), mask).joined(separator: "\n")
    }
}
