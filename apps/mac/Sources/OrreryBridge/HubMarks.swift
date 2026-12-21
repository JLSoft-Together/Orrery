import Foundation
@preconcurrency import OrreryFFI

public struct HubMenuItem: Sendable, Equatable {
    public let index: Int
    public let label: String
    public let selected: Bool
    public let isOther: Bool
    public let isSubmit: Bool

    public init(index: Int, label: String, selected: Bool = false, isOther: Bool = false, isSubmit: Bool = false) {
        self.index = index
        self.label = label
        self.selected = selected
        self.isOther = isOther
        self.isSubmit = isSubmit
    }
}

public struct HubMenu: Sendable, Equatable {
    public let owner: String
    public let kind: String
    public let agent: String
    public let question: String
    public let numbered: Bool
    public let items: [HubMenuItem]

    public init(owner: String, kind: String, agent: String, question: String, numbered: Bool, items: [HubMenuItem]) {
        self.owner = owner
        self.kind = kind
        self.agent = agent
        self.question = question
        self.numbered = numbered
        self.items = items
    }

    init(_ dto: MenuChoicesDto) {
        self.init(
            owner: dto.owner, kind: dto.kind, agent: dto.agent, question: dto.question, numbered: dto.numbered,
            items: dto.items.map { HubMenuItem(index: Int($0.index), label: $0.label, selected: $0.selected, isOther: $0.isOther, isSubmit: $0.isSubmit) }
        )
    }
}

public enum MenuAnswer {
    public static func item(forKey key: String, in menu: HubMenu) -> Int? {
        guard menu.numbered, let n = Int(key) else { return nil }
        guard let item = menu.items.first(where: { $0.index == n }), !item.isOther, !item.isSubmit else { return nil }
        return item.index
    }
}

public struct HubCommand: Sendable, Equatable, Identifiable {
    public let id: UInt64
    public let trusted: Bool
    public let command: String
    public let exitCode: Int
    public let elapsedMs: UInt64
    public let endedAt: UInt64
    public let line: Int
    public let hash: UInt64

    public init(id: UInt64, trusted: Bool, command: String, exitCode: Int, elapsedMs: UInt64, endedAt: UInt64, line: Int, hash: UInt64 = 0) {
        self.id = id
        self.trusted = trusted
        self.command = command
        self.exitCode = exitCode
        self.elapsedMs = elapsedMs
        self.endedAt = endedAt
        self.line = line
        self.hash = hash
    }
}

public struct HubBookmark: Sendable, Equatable, Identifiable {
    public let id: UInt64
    public let kind: String
    public let line: Int
    public let detail: String
    public let hash: UInt64

    public init(id: UInt64, kind: String, line: Int, detail: String, hash: UInt64 = 0) {
        self.id = id
        self.kind = kind
        self.line = line
        self.detail = detail
        self.hash = hash
    }
}

public struct HubHistoryEntry: Sendable, Equatable {
    public let command: String
    public let code: Int
    public let ms: UInt64
    public let at: UInt64

    public init(command: String, code: Int, ms: UInt64, at: UInt64) {
        self.command = command
        self.code = code
        self.ms = ms
        self.at = at
    }
}

public struct HubBookmarkToggle: Sendable, Equatable {
    public let added: UInt64?
    public let removed: UInt64?
}

public struct HubMarks: Sendable, Equatable {
    public var finished: [HubCommand] = []
    public var dropped: [UInt64] = []
    public var running: UInt64?
    public var runningChanged = false
    public var bookmarks: [HubBookmark] = []
    public var bookmarksDropped: [UInt64] = []
    public var history: [HubHistoryEntry] = []

    public init() {}

    init(_ dto: MarksDto) {
        finished = dto.finished.map {
            HubCommand(id: $0.id, trusted: $0.trusted, command: $0.command, exitCode: Int($0.exitCode), elapsedMs: $0.elapsedMs, endedAt: $0.endedAt, line: Int($0.line), hash: $0.hash)
        }
        dropped = dto.dropped
        running = dto.running
        runningChanged = dto.runningChanged
        bookmarks = dto.bookmarks.map { HubBookmark(id: $0.id, kind: $0.kind, line: Int($0.line), detail: $0.detail, hash: $0.hash) }
        bookmarksDropped = dto.bookmarksDropped
        history = dto.history.map { HubHistoryEntry(command: $0.cmd, code: Int($0.code), ms: $0.ms, at: $0.at) }
    }
}

public struct ShellMarks: Sendable, Equatable {
    public static let historyCap = 200

    public private(set) var commands: [HubCommand] = []
    public private(set) var bookmarks: [HubBookmark] = []
    public private(set) var history: [HubHistoryEntry] = []
    public private(set) var running: UInt64?

    public init() {}

    public var last: HubCommand? { commands.last }

    public mutating func apply(_ marks: HubMarks) {
        if !marks.dropped.isEmpty {
            let gone = Set(marks.dropped)
            commands.removeAll { gone.contains($0.id) }
        }
        for c in marks.finished {
            if let i = commands.firstIndex(where: { $0.id == c.id }) { commands[i] = c } else { commands.append(c) }
        }
        if !marks.bookmarksDropped.isEmpty {
            let gone = Set(marks.bookmarksDropped)
            bookmarks.removeAll { gone.contains($0.id) }
        }
        for b in marks.bookmarks {
            if let i = bookmarks.firstIndex(where: { $0.id == b.id }) { bookmarks[i] = b } else { bookmarks.append(b) }
        }
        history.append(contentsOf: marks.history)
        if history.count > Self.historyCap { history.removeFirst(history.count - Self.historyCap) }
        if marks.runningChanged { running = marks.running }
    }

    public func bookmark(atLine line: Int) -> HubBookmark? {
        bookmarks.first { $0.line == line }
    }
}
