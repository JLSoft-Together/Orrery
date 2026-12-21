import Foundation
@preconcurrency import OrreryFFI

public enum TermLinkTarget: Sendable, Equatable {
    case url(String)
    case file(path: String, line: Int?, col: Int?)
}

public struct TermLink: Sendable, Equatable {
    public let start: Int
    public let end: Int
    public let text: String
    public let target: TermLinkTarget

    public init(start: Int, end: Int, text: String, target: TermLinkTarget) {
        self.start = start
        self.end = end
        self.text = text
        self.target = target
    }
}

public enum TermLinksBridge {
    public static func find(_ text: String, cwd: String?) -> [TermLink] {
        OrreryFFI.termFindLinks(text: text, cwd: cwd).map { d in
            let target: TermLinkTarget = switch d.kind {
            case .url: .url(d.url)
            case .file: .file(path: d.path, line: d.line.map(Int.init), col: d.col.map(Int.init))
            }
            return TermLink(start: Int(d.start), end: Int(d.end), text: d.text, target: target)
        }
    }

    public static func joinWrapped(_ selection: String, uris: [String] = [], cols: Int) -> String {
        OrreryFFI.termJoinWrappedLinks(selection: selection, uris: uris, cols: UInt32(clamping: max(cols, 0)))
    }
}

public enum TermAnchorBridge {
    public static let radius = 5

    public static func hash(_ text: String) -> UInt64 {
        OrreryFFI.termRowHash(text: text)
    }

    public static func relocate(hash: UInt64, old: Int, firstAbs: Int, hashes: [UInt64]) -> Int? {
        OrreryFFI.termRelocateRow(hash: hash, old: Int64(old), firstAbs: Int64(firstAbs), hashes: hashes).map(Int.init)
    }
}
