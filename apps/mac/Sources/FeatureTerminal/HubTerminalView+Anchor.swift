import SwiftTerm
import OrreryBridge

extension HubTerminalView {
    func anchorRows(_ range: Range<Int>) -> [Int: String] {
        guard !range.isEmpty, let snap = terminalContentSnapshot(region: .rows(range)) else { return [:] }
        var out: [Int: String] = [:]
        out.reserveCapacity(snap.rows.count)
        for r in snap.rows { out[r.absoluteRow] = r.text }
        return out
    }

    func anchorLiveTop() -> Int {
        terminalContentSnapshot(region: .rows(0..<0))?.liveTopRow ?? 0
    }

    func anchoredLines(_ items: [(line: Int, hash: UInt64)]) -> [Int] {
        let commands = Set(marks.commands.map { CommandKey(line: $0.line, hash: $0.hash) })
        let bookmarks = Set(marks.bookmarks.map { CommandKey(line: $0.line, hash: $0.hash) })
        return TermAnchor.lines(
            items,
            keepMissed: { commands.contains(CommandKey(line: $0, hash: $1)) && !bookmarks.contains(CommandKey(line: $0, hash: $1)) },
            rows: { [self] in anchorRows($0) }
        )
    }

    private struct CommandKey: Hashable {
        let line: Int
        let hash: UInt64
    }
}
