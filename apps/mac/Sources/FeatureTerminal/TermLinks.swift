import AppKit
import SwiftTerm
import OrreryBridge

struct TermCellText: Equatable {
    let text: String
    let width: Int
}

struct TermRow: Equatable {
    let abs: Int
    let wrapped: Bool
    let cells: [TermCellText]

    init(abs: Int, wrapped: Bool, cells: [TermCellText]) {
        self.abs = abs
        self.wrapped = wrapped
        self.cells = cells
    }

    init(_ s: TerminalContentRowSnapshot) {
        self.init(abs: s.absoluteRow, wrapped: s.isWrapped, cells: s.cells.map { TermCellText(text: $0.text, width: $0.width) })
    }
}

struct TermLinkSpan: Equatable {
    let abs: Int
    let colStart: Int
    let colEnd: Int
}

struct TermLinkHit: Equatable {
    let link: TermLink
    let spans: [TermLinkSpan]
}

enum TermLinks {
    typealias Finder = (String, String?) -> [TermLink]

    static func hit(rows: [TermRow], rowIndex: Int, col: Int, cwd: String?, find: Finder = { TermLinksBridge.find($0, cwd: $1) }) -> TermLinkHit? {
        guard rows.indices.contains(rowIndex), col >= 0 else { return nil }
        var first = rowIndex
        while first > 0, rows[first].wrapped { first -= 1 }
        var last = rowIndex
        while last + 1 < rows.count, rows[last + 1].wrapped { last += 1 }
        var text = ""
        var offsets: [[Int]] = []
        var cursor = 0
        for r in first...last {
            var row: [Int] = []
            var prev = cursor
            for cell in rows[r].cells {
                if cell.width == 0 {
                    row.append(prev)
                    continue
                }
                let t = cell.text.isEmpty || cell.text == "\u{0}" ? " " : cell.text
                prev = cursor
                row.append(cursor)
                text += t
                cursor += t.utf16.count
            }
            offsets.append(row)
        }
        let local = rowIndex - first
        guard offsets[local].indices.contains(col) else { return nil }
        let at = offsets[local][col]
        guard let link = find(text, cwd).first(where: { $0.start <= at && at < $0.end }) else { return nil }
        var spans: [TermLinkSpan] = []
        for (i, row) in offsets.enumerated() {
            let cols = row.indices.filter { row[$0] >= link.start && row[$0] < link.end }
            if let a = cols.first, let b = cols.last { spans.append(TermLinkSpan(abs: rows[first + i].abs, colStart: a, colEnd: b + 1)) }
        }
        return TermLinkHit(link: link, spans: spans)
    }
}

enum TermLinkOpen {
    @MainActor
    static func open(_ target: TermLinkTarget, file: ((String, Int?, Int?) -> Void)?) {
        switch target {
        case .url(let raw):
            guard let url = URL(string: raw), let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https" else { return }
            NSWorkspace.shared.open(url)
        case .file(let path, let line, let col):
            if let file {
                file(path, line, col)
            } else if FileManager.default.fileExists(atPath: path) {
                NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)])
            }
        }
    }
}
