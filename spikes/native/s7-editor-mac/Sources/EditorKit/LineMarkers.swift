import Foundation

enum DiffMark: UInt8 {
    case added
    case modified
    case deleted
}

struct LineMarkers {
    private(set) var diff: [Int: DiffMark] = [:]
    private(set) var bookmarks: Set<Int> = []

    mutating func setDiff(_ line: Int, _ mark: DiffMark?) {
        if let mark { diff[line] = mark } else { diff.removeValue(forKey: line) }
    }

    mutating func toggleBookmark(_ line: Int) {
        if bookmarks.contains(line) { bookmarks.remove(line) } else { bookmarks.insert(line) }
    }

    mutating func applyEdit(firstLine: Int, removedLines: Int, insertedLines: Int) {
        let delta = insertedLines - removedLines
        let lastRemoved = firstLine + removedLines - 1
        func shift(_ l: Int) -> Int? {
            if l < firstLine { return l }
            if l > lastRemoved { return l + delta }
            let rel = l - firstLine
            return rel < insertedLines ? l : nil
        }
        var nd: [Int: DiffMark] = [:]
        for (l, m) in diff { if let n = shift(l) { nd[n] = m } }
        diff = nd
        var nb: Set<Int> = []
        for l in bookmarks { if let n = shift(l) { nb.insert(n) } }
        bookmarks = nb
    }
}
