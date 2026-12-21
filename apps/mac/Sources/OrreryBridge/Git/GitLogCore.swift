import Foundation
@preconcurrency import OrreryFFI

public enum GitLogCmdKind: Sendable, Equatable {
    case refs, page, commit, debounce, cancelDebounce, watch, unwatch
}

public struct GitLogCmd: Sendable, Equatable {
    public var kind: GitLogCmdKind
    public var run: UInt64
    public var append: Bool
    public var hash: String
    public var ms: UInt64
    public var raw: String
    public var root: String? = nil

    public static func parse(_ text: String) -> [GitLogCmd] {
        guard let data = text.data(using: .utf8), let list = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] else { return [] }
        return list.compactMap { o in
            let kind: GitLogCmdKind
            switch o["t"] as? String {
            case "refs": kind = .refs
            case "page": kind = .page
            case "commit": kind = .commit
            case "debounce": kind = .debounce
            case "cancelDebounce": kind = .cancelDebounce
            case "watch": kind = .watch
            case "unwatch": kind = .unwatch
            default: return nil
            }
            let raw = (try? JSONSerialization.data(withJSONObject: o)).flatMap { String(data: $0, encoding: .utf8) } ?? "{}"
            return GitLogCmd(
                kind: kind, run: (o["run"] as? NSNumber)?.uint64Value ?? 0, append: o["append"] as? Bool ?? false,
                hash: o["hash"] as? String ?? "", ms: (o["ms"] as? NSNumber)?.uint64Value ?? 0, raw: raw, root: o["root"] as? String
            )
        }
    }
}

public struct GitLogFilters: Codable, Sendable, Equatable {
    public var text = ""
    public var regex = false
    public var matchCase = false
    public var branch: String?
    public var notRef: String?
    public var author: String?
    public var date = "any"
    public var from = ""
    public var to = ""
    public var paths: [String] = []

    public init() {}

    public var hasAny: Bool {
        !(branch ?? "").isEmpty || !(notRef ?? "").isEmpty || !(author ?? "").isEmpty
            || !text.trimmingCharacters(in: .whitespaces).isEmpty || !paths.isEmpty || date != "any"
    }

    public static let datePresets = ["any", "24h", "7d", "30d", "custom"]

    public static var clearPatch: [String: Any] { [
        "text": "", "branch": NSNull(), "notRef": NSNull(), "author": NSNull(), "date": "any", "from": "", "to": "", "paths": [String]()
    ] }
}

public struct GitLogRef: Codable, Sendable, Equatable {
    public var ref: String
    public var name: String
    public var hash: String? = nil
    public var upstream: String? = nil
    public var ahead: Int? = nil
    public var behind: Int? = nil
    public var gone: Bool? = nil
}

public struct GitLogRemote: Codable, Sendable, Equatable {
    public var name: String
    public var refs: [GitLogRef]
}

public struct GitLogRefs: Codable, Sendable, Equatable {
    public var local: [GitLogRef]
    public var remotes: [GitLogRemote]
    public var tags: [GitLogRef]
    public var me: String?

    public var all: [GitLogRef] { local + remotes.flatMap(\.refs) + tags }
}

public struct GitLogHead: Codable, Sendable, Equatable {
    public var branch: String?
    public var hash: String?
}

public struct GitCommitFile: Codable, Sendable, Equatable, Identifiable {
    public var path: String
    public var origPath: String?
    public var kind: String
    public var added: Int?
    public var removed: Int?
    public var binary: Bool?
    public var id: String { path }

    public var letter: String {
        switch kind {
        case "added": "A"
        case "deleted": "D"
        case "renamed": "R"
        case "copied": "C"
        case "typechange": "T"
        default: "M"
        }
    }
}

public struct GitCommitDetail: Codable, Sendable, Equatable {
    public var ok: Bool
    public var error: String?
    public var hash: String?
    public var parents: [String]?
    public var author: String?
    public var email: String?
    public var authorTime: Int?
    public var committer: String?
    public var commitTime: Int?
    public var message: String?
    public var files: [GitCommitFile]?
    public var truncated: Bool?
}

public struct GitLogSnapshot: Decodable, Sendable, Equatable {
    public var root: String?
    public var error: String?
    public var pageError: String?
    public var filters: GitLogFilters
    public var more: Bool
    public var loading: Bool
    public var loadingMore: Bool
    public var selected: String?
    public var detail: GitCommitDetail?
    public var detailLoading: Bool
    public var mode: String
    public var authors: [String]
    public var head: GitLogHead?
    public var remotes: [String]
    public var refs: GitLogRefs?
    public var count: Int
    public var lanes: Int
    public var revealed: Bool?

    public static let empty = GitLogSnapshot(
        filters: GitLogFilters(), more: false, loading: true, loadingMore: false, detailLoading: false, mode: "graph",
        authors: [], remotes: [], count: 0, lanes: 1
    )

    public init(
        root: String? = nil, error: String? = nil, pageError: String? = nil, filters: GitLogFilters, more: Bool, loading: Bool,
        loadingMore: Bool, selected: String? = nil, detail: GitCommitDetail? = nil, detailLoading: Bool, mode: String, authors: [String],
        head: GitLogHead? = nil, remotes: [String], refs: GitLogRefs? = nil, count: Int, lanes: Int, revealed: Bool? = nil
    ) {
        self.root = root
        self.error = error
        self.pageError = pageError
        self.filters = filters
        self.more = more
        self.loading = loading
        self.loadingMore = loadingMore
        self.selected = selected
        self.detail = detail
        self.detailLoading = detailLoading
        self.mode = mode
        self.authors = authors
        self.head = head
        self.remotes = remotes
        self.refs = refs
        self.count = count
        self.lanes = lanes
        self.revealed = revealed
    }
}

public struct GitGraphEdge: Codable, Sendable, Equatable {
    public var from: Int
    public var to: Int
    public var color: Int
    public var half: String
}

public struct GitGraphRow: Codable, Sendable, Equatable {
    public var lane: Int
    public var color: Int
    public var edges: [GitGraphEdge]
    public var width: Int
}

public struct GitLogLabel: Codable, Sendable, Equatable {
    public var kind: String
    public var name: String
    public var text: String
}

public struct GitLogRow: Codable, Sendable, Equatable, Identifiable {
    public var hash: String
    public var parents: Int
    public var author: String
    public var email: String
    public var time: Int
    public var subject: String
    public var labels: [GitLogLabel]
    public var graph: GitGraphRow
    public var id: String { hash }
    public var merge: Bool { parents > 1 }
}

public final class GitLogEngine: @unchecked Sendable {
    private let ffi: GitLogFfi
    public static let debounceMs: UInt64 = 250

    public init(cwd: String, debounceMs: UInt64 = GitLogEngine.debounceMs) {
        ffi = GitLogFfi(cwd: cwd, debounceMs: debounceMs)
    }

    private var tz: Int32 { Int32(TimeZone.current.secondsFromGMT() / 60) }
    private var now: Int64 { Int64(Date().timeIntervalSince1970 * 1000) }

    public func start() -> [GitLogCmd] { GitLogCmd.parse(ffi.start()) }
    public func reload() -> [GitLogCmd] { GitLogCmd.parse(ffi.reload()) }
    public func refreshIfMoved() -> [GitLogCmd] { GitLogCmd.parse(ffi.refreshIfMoved()) }
    public func setCwd(_ cwd: String) -> [GitLogCmd] { GitLogCmd.parse(ffi.setCwd(cwd: cwd)) }
    public func dispose() -> [GitLogCmd] { GitLogCmd.parse(ffi.dispose()) }
    public func loadMore() -> [GitLogCmd] { GitLogCmd.parse(ffi.loadMore(nowMs: now, tzMin: tz)) }
    public func select(_ hash: String?) -> [GitLogCmd] { GitLogCmd.parse(ffi.select(hash: hash)) }
    public func debounceFired() -> [GitLogCmd] { GitLogCmd.parse(ffi.debounceFired(nowMs: now, tzMin: tz)) }
    public func reveal(_ hash: String, maxPages: UInt32 = 10) -> [GitLogCmd] { GitLogCmd.parse(ffi.reveal(hash: hash, maxPages: maxPages, nowMs: now, tzMin: tz)) }

    public func setFilters(_ patch: [String: Any]) -> [GitLogCmd] {
        guard let data = try? JSONSerialization.data(withJSONObject: patch), let text = String(data: data, encoding: .utf8) else { return [] }
        return GitLogCmd.parse((try? ffi.setFilters(patchJson: text)) ?? "[]")
    }

    public func onRefs(_ cmd: GitLogCmd, reply: String) -> [GitLogCmd] {
        GitLogCmd.parse((try? ffi.onRefs(run: cmd.run, replyJson: reply, nowMs: now, tzMin: tz)) ?? "[]")
    }

    public func onPage(_ cmd: GitLogCmd, reply: String) -> [GitLogCmd] {
        GitLogCmd.parse((try? ffi.onPage(run: cmd.run, append: cmd.append, replyJson: reply, nowMs: now, tzMin: tz)) ?? "[]")
    }

    public func onCommit(_ cmd: GitLogCmd, reply: String) -> [GitLogCmd] {
        GitLogCmd.parse((try? ffi.onCommit(run: cmd.run, hash: cmd.hash, replyJson: reply)) ?? "[]")
    }

    public func snapshot() -> GitLogSnapshot {
        guard let data = ffi.stateJson().data(using: .utf8), let s = try? JSONDecoder().decode(GitLogSnapshot.self, from: data) else { return .empty }
        return s
    }

    public func rows(_ range: Range<Int>) -> [GitLogRow] {
        guard let data = ffi.rowsJson(from: UInt32(range.lowerBound), to: UInt32(range.upperBound)).data(using: .utf8) else { return [] }
        return (try? JSONDecoder().decode([GitLogRow].self, from: data)) ?? []
    }

    public static func run(_ cmd: GitLogCmd) -> String {
        (try? gitLogRun(cmdJson: cmd.raw)) ?? #"{"ok":false,"error":"failed"}"#
    }

    public static func contains(root: String, hash: String) -> [String]? {
        guard let o = object(gitLogContains(root: root, hash: hash)), o["ok"] as? Bool == true else { return nil }
        return o["branches"] as? [String]
    }

    public static func diff(root: String, hash: String, file: GitCommitFile, whitespace: String = "none") -> GitCommitDiff {
        let text = gitLogDiff(root: root, hash: hash, path: file.path, whitespace: whitespace, origPath: file.origPath)
        guard let o = object(text), o["ok"] as? Bool == true else { return .error }
        if o["binary"] as? Bool == true { return .binary }
        if o["tooLarge"] as? Bool == true { return .tooLarge }
        return .text(o["text"] as? String ?? "")
    }

    private static func object(_ text: String) -> [String: Any]? {
        text.data(using: .utf8).flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: Any] }
    }
}

public enum GitCommitDiff: Sendable, Equatable {
    case text(String)
    case binary, tooLarge, error
}
