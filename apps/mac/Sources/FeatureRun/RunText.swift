import Foundation
import OrreryUI

enum RunText {
    static func fill(_ template: String, _ args: [String: String]) -> String {
        args.reduce(template) { $0.replacingOccurrences(of: "{\($1.key)}", with: $1.value) }
    }

    static func t(_ key: String, _ args: [String: String] = [:]) -> String {
        fill(L.s(key), args)
    }

    static func join(_ root: String, _ file: String) -> String {
        if file.hasPrefix("/") { return file }
        return (root.hasSuffix("/") ? String(root.dropLast()) : root) + "/" + file
    }
}
