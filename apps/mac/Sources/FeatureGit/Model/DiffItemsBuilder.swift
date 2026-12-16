import Foundation
import OrreryBridge
import OrreryUI

public enum DiffItemsBuilder {
    public static let orphanBase = 1_000_000_000

    public static func key(hunk: Int, line: Int) -> Int { hunk * 1_000_000 + line }

    public static func build(_ inline: DiffInline, rows: [CodeLine], rowIDs: [Int: Int], hunkBars: Bool) -> [DiffViewItem] {
        var out: [DiffViewItem] = []
        out.reserveCapacity(inline.items.count + 1)
        if hunkBars, let first = inline.items.first, first.kind != .gap { out.append(.gap(id: "g0", hunk: 0)) }
        for (i, item) in inline.items.enumerated() {
            switch item.kind {
            case .gap:
                out.append(.gap(id: item.id, hunk: item.hunk))
            case .fold:
                out.append(.fold(id: item.id, key: item.foldKey, count: item.count))
            default:
                let line = codeLine(item, index: i, rows: rows, rowIDs: rowIDs)
                out.append(.row(DiffViewRow(line: line, block: item.block, firstInBlock: item.firstInBlock, rowID: item.id)))
            }
        }
        return out
    }

    static func codeLine(_ item: DiffItem, index: Int, rows: [CodeLine], rowIDs: [Int: Int]) -> CodeLine {
        if let id = rowIDs[key(hunk: item.hunk, line: item.line)], rows.indices.contains(id) {
            var line = rows[id]
            line.wordMarks = item.marks
            return line
        }
        let tone: CodeLineTone = switch item.kind {
        case .added: .added
        case .removed: .removed
        case .note: .meta
        default: .plain
        }
        return CodeLine(
            id: orphanBase + index, gutter: item.old.map(String.init) ?? "", gutter2: item.new.map(String.init) ?? "",
            text: item.text, tone: tone, wordMarks: item.marks
        )
    }
}
