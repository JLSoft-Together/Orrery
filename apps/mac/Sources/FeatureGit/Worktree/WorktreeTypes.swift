import Foundation
import OrreryBridge

public struct WorktreeSession: Sendable, Equatable, Identifiable {
    public var id: String
    public var cwd: String
    public var title: String
    public var status: SessionStatus
    public var ended: Bool

    public init(id: String, cwd: String, title: String, status: SessionStatus, ended: Bool = false) {
        self.id = id
        self.cwd = cwd
        self.title = title
        self.status = status
        self.ended = ended
    }
}

public struct WorktreeCompare: Sendable, Equatable {
    public var base: String
    public var ahead: Int
    public var behind: Int
    public var files: Int
    public var merged: Bool

    static func parse(_ v: JSONValue) -> WorktreeCompare {
        WorktreeCompare(base: v["base"]?.string ?? "", ahead: v["ahead"]?.int ?? 0, behind: v["behind"]?.int ?? 0, files: v["files"]?.int ?? 0, merged: v["merged"]?.bool ?? false)
    }
}

public struct WorktreeRow: Sendable, Equatable, Identifiable {
    public var root: String
    public var path: String
    public var branch: String?
    public var base: String?
    public var mergedInto: String?
    public var clean: Bool?
    public var lastSubject: String?
    public var eligible: Bool
    public var reasons: [String]
    public var id: String { path }

    public var name: String { branch ?? (path as NSString).lastPathComponent }

    static func parse(_ v: JSONValue) -> WorktreeRow? {
        guard let root = v["root"]?.string, let path = v["path"]?.string else { return nil }
        return WorktreeRow(
            root: root, path: path, branch: v["branch"]?.string, base: v["base"]?.string, mergedInto: v["mergedInto"]?.string,
            clean: v["clean"]?.bool, lastSubject: v["lastCommit"]?["subject"]?.string, eligible: v["eligible"]?.bool ?? false,
            reasons: v["reasons"]?.array?.compactMap(\.string) ?? []
        )
    }
}

public struct WorktreeFile: Sendable, Equatable {
    public var path: String
    public var status: String
    public var added: Int
    public var removed: Int
    public var binary: Bool

    public var statusKey: String {
        switch status {
        case "A", "added": "m3.wt.file.added"
        case "D", "deleted": "m3.wt.file.deleted"
        case "R", "renamed": "m3.wt.file.renamed"
        default: "m3.wt.file.modified"
        }
    }
}

public struct WorktreeFiles: Sendable, Equatable {
    public static let shown = 40

    public var files: [WorktreeFile]
    public var truncated: Bool
}

public enum WorktreeMergeMode: String, Sendable, Equatable {
    case ff, squash
}

public enum WorktreeText {
    public static func reasonKey(_ reason: String) -> String {
        switch reason {
        case "dirty", "notMerged", "recent", "open", "locked", "missing", "base", "link", "tooBig", "changed", "unsaved": "m3.wt.why." + reason
        default: "m3.wt.why.unknown"
        }
    }

    public static func errorKey(_ code: String) -> String {
        switch code {
        case "dirty": "m3.wt.err.dirty"
        case "dirty-base": "m3.wt.err.dirtyBase"
        case "not-ff": "m3.wt.err.notFf"
        case "conflict": "m3.wt.err.conflict"
        case "empty": "m3.wt.err.empty"
        case "main": "m3.wt.err.main"
        case "unknown", "not-repo": "m3.wt.err.unknown"
        case "busy": "m3.wt.err.busy"
        case "nothing": "m3.wt.err.nothing"
        case "invalid-name": "m3.wt.err.invalidName"
        case "git": "m3.wt.err.git"
        case "timeout": "m3.wt.err.timeout"
        case "denied": "m3.err.denied"
        case "unavailable": "m3.err.unavailable"
        default: "m3.err.failed"
        }
    }
}
