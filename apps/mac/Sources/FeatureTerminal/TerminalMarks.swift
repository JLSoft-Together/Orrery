import Foundation
import OrreryBridge

public struct MarkCommandRow: Equatable, Identifiable, Sendable {
    public let id: UInt64
    public let command: String
    public let status: SessionStatus
    public let exitCode: Int
    public let elapsed: String?
    public let line: Int
    public let bookmarked: Bool
}

public struct MarkBookmarkRow: Equatable, Identifiable, Sendable {
    public let id: UInt64
    public let line: Int
    public let detail: String
}

public struct MarkHistoryRow: Equatable, Identifiable, Sendable {
    public let id: Int
    public let command: String
    public let status: SessionStatus
    public let exitCode: Int
    public let elapsed: String?
}

public struct MarksPanel: Equatable, Sendable {
    public var commands: [MarkCommandRow] = []
    public var bookmarks: [MarkBookmarkRow] = []
    public var history: [MarkHistoryRow] = []
    public var running = false

    public var isEmpty: Bool { commands.isEmpty && bookmarks.isEmpty && history.isEmpty && !running }
}

public enum MarksPresentation {
    public static let rowCap = 50

    public static func make(_ marks: ShellMarks) -> MarksPanel {
        var panel = MarksPanel()
        panel.running = marks.running != nil
        panel.commands = marks.commands.reversed().prefix(rowCap).map { c in
            MarkCommandRow(
                id: c.id, command: clean(c.command), status: c.exitCode == 0 ? .done : .error, exitCode: c.exitCode,
                elapsed: elapsed(ms: c.elapsedMs), line: c.line, bookmarked: marks.bookmark(atLine: c.line) != nil
            )
        }
        panel.bookmarks = marks.bookmarks.sorted { $0.line < $1.line }.map {
            MarkBookmarkRow(id: $0.id, line: $0.line, detail: clean($0.detail))
        }
        panel.history = marks.history.reversed().prefix(rowCap).enumerated().map { i, h in
            MarkHistoryRow(id: i, command: clean(h.command), status: h.code == 0 ? .done : .error, exitCode: h.code, elapsed: elapsed(ms: h.ms))
        }
        return panel
    }

    static func clean(_ text: String) -> String {
        text.replacingOccurrences(of: "\n", with: " ").trimmingCharacters(in: .whitespaces)
    }

    static func elapsed(ms: UInt64) -> String? {
        ms == 0 ? nil : Format.duration(Double(ms) / 1000)
    }
}
