import CoreGraphics
import Foundation

public enum SplitHint {
    public static let minPanes = 5
    public static let minWidth: CGFloat = 360
    public static let minHeight: CGFloat = 180
    public static let skipKey = "ccm.next.splitHintSkip"
    public static let skipMax = 200

    public struct PaneSize: Equatable, Sendable {
        public var key: String
        public var width: CGFloat
        public var height: CGFloat

        public init(key: String, width: CGFloat, height: CGFloat) {
            self.key = key
            self.width = width
            self.height = height
        }
    }

    public struct Hint: Equatable, Sendable {
        public var total: Int
        public var keys: [String]
    }

    public static func isCramped(_ p: PaneSize) -> Bool { p.width < minWidth || p.height < minHeight }

    public static func suggestion(_ panes: [PaneSize]) -> [String]? {
        guard panes.count >= minPanes, !panes.contains(where: { !($0.width > 0) || !($0.height > 0) }) else { return nil }
        let small = panes.filter(isCramped)
        if small.isEmpty { return nil }
        if small.count < panes.count { return small.map(\.key) }
        return panes.suffix(panes.count / 2).map(\.key)
    }

    public static func hint(panes: [PaneSize], skipped: [String], signature: String) -> Hint? {
        guard !skipped.contains(signature), let keys = suggestion(panes), keys.count < panes.count else { return nil }
        return Hint(total: panes.count, keys: keys)
    }

    public static func signature(_ keys: [String]) -> String { keys.sorted().joined(separator: ",") }

    public static func parseSkipped(_ raw: String?) -> [String] {
        guard let raw, let data = raw.data(using: .utf8), let list = try? JSONDecoder().decode([String].self, from: data) else { return [] }
        return Array(list.suffix(skipMax))
    }

    public static func addSkipped(_ list: [String], _ key: String) -> [String] {
        Array((list.filter { $0 != key } + [key]).suffix(skipMax))
    }

    public static func encode(_ list: [String]) -> String {
        (try? JSONEncoder().encode(list)).flatMap { String(data: $0, encoding: .utf8) } ?? "[]"
    }
}
