import Foundation
import OrreryBridge

public enum EntryOp: Sendable, Equatable {
    case new(parent: String, directory: Bool)
    case rename(path: String, directory: Bool)
}

public struct TrashAsk: Sendable, Equatable {
    public var path: String
    public var directory: Bool
    public var name: String { (path as NSString).lastPathComponent }
}

public struct EntryState: Sendable, Equatable {
    public var op: EntryOp?
    public var name = ""
    public var error: String?
    public var trash: TrashAsk?
    public var busy = false

    public var locked: Bool { error == EntryRules.dirtyKey }
    public var denied: Bool { error == EntryRules.deniedKey }
}

enum EntryOutcome: Equatable {
    case done
    case failed(String)
}

enum EntryRules {
    static let dirtyKey = "files.entry.dirty"
    static let deniedKey = "files.entry.err.denied"
    static let failedKey = "files.entry.err.failed"
    static let reasons = ["empty", "space", "control", "separator", "character", "reserved", "dot", "device", "long"]

    static func outcome(_ reply: Result<JSONValue, ChannelError>) -> EntryOutcome {
        guard case .success(let v) = reply else { return .failed(failedKey) }
        if v["ok"]?.bool == true { return .done }
        switch v["error"]?.string {
        case "invalid":
            let reason = v["reason"]?.string ?? ""
            return .failed(reasons.contains(reason) ? "files.entry.bad.\(reason)" : failedKey)
        case "exists": return .failed("files.entry.err.exists")
        case "denied": return .failed(deniedKey)
        case "missing": return .failed("files.entry.err.missing")
        case "busy": return .failed("files.entry.err.busy")
        default: return .failed(failedKey)
        }
    }

    static func parent(_ path: String) -> String { (path as NSString).deletingLastPathComponent }

    static func within(_ path: String, _ root: String) -> Bool {
        let p = path.lowercased()
        var r = root.lowercased()
        while r.count > 1, r.hasSuffix("/") { r.removeLast() }
        return p == r || p.hasPrefix(r + "/")
    }

    static func moved(_ path: String, from: String, to: String) -> String {
        within(path, from) ? to + String(path.dropFirst(from.count)) : path
    }
}
