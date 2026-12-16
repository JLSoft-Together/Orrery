import Foundation
import OrreryBridge

public enum PaletteRank {
    public static let groupCap = 5
    public static let fileLimit = 50
    public static let filesMinQuery = 2

    public struct Hay: Sendable {
        public var label: String
        public var rest: String

        public init(label: String, rest: String = "") {
            self.label = label
            self.rest = rest
        }
    }

    public static func rank(_ query: String, _ items: [Hay]) -> [Int] {
        PaletteBridge.rank(query, items.map { ($0.label, $0.rest) })
    }

    public static func matchFiles(_ files: [String], _ query: String, scoped: Bool) -> (hits: [Int], cut: Bool) {
        let all = PaletteBridge.matchFiles(files, query.trimmingCharacters(in: .whitespaces), min: scoped ? 0 : filesMinQuery, limit: fileLimit + 1)
        return (Array(all.prefix(fileLimit)), all.count > fileLimit)
    }

    public enum Capped: Equatable, Sendable {
        case item(Int)
        case more(PaletteKind, Int)
    }

    public static func cap(_ visible: [Int], section: (Int) -> PaletteKind, limit: Int = groupCap) -> [Capped] {
        var order: [PaletteKind] = []
        for ix in visible where !order.contains(section(ix)) { order.append(section(ix)) }
        var out: [Capped] = []
        for s in order {
            let members = visible.filter { section($0) == s }
            out += members.prefix(limit).map { .item($0) }
            if members.count > limit { out.append(.more(s, members.count - limit)) }
        }
        return out
    }
}
