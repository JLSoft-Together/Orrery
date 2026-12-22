import Foundation

struct TermScanRow: Equatable {
    var abs: Int
    var wrapped: Bool
    var text: String
}

struct TermScanCursor: Equatable {
    static let maxLines = 5000

    private(set) var floor = 0
    private(set) var next = 0
    private(set) var end = 0

    mutating func expire(_ row: Int) {
        floor = max(floor, row)
        next = max(next, floor)
    }

    mutating func range(liveTop: Int, rows: Int) -> Range<Int> {
        let bottom = liveTop + rows - 1
        if floor > bottom + 1 {
            floor = liveTop
            next = liveTop
        }
        let from = max(floor, min(next, liveTop))
        let want = min(max(bottom - from + 1, 0), Self.maxLines)
        return (bottom + 1 - want)..<(bottom + 1)
    }

    mutating func lines(_ rows: [TermScanRow], liveTop: Int, cursorRow: Int, cursorColumn: Int) -> [String] {
        let from = max(floor, min(next, liveTop))
        let partial = cursorColumn > 0 ? cursorRow : nil
        next = liveTop
        end = cursorRow
        return Self.join(rows.filter { $0.abs >= from && $0.abs != partial })
    }

    static func join(_ rows: [TermScanRow]) -> [String] {
        var out: [String] = []
        for row in rows {
            if row.wrapped, !out.isEmpty {
                out[out.count - 1] += row.text
            } else {
                out.append(row.text)
            }
        }
        return out.map { line in
            var s = Substring(line)
            while s.last == " " || s.last == "\u{0}" { s = s.dropLast() }
            return String(s)
        }
    }
}
