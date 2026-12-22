import Foundation
import OrreryBridge

public enum EditNote: Sendable, Equatable {
    case conflict(Double)
    case failed(String)
    case gone
}

public enum EditConfirm: Sendable, Equatable {
    case reload
    case keep(Double)
}

public enum EditLeave: Sendable, Equatable {
    case close
    case tab
    case open(String)
}

public enum AutoSaveTrigger: Sendable, Equatable, CaseIterable {
    case delay, blur, window
}

public struct AutoSavePrefs: Sendable, Equatable {
    public var mode: String
    public var delayMs: Int

    public init(mode: String = "off", delayMs: Int = 1000) {
        self.mode = mode
        self.delayMs = delayMs
    }

    public var isOn: Bool { mode != "off" }

    public func accepts(_ trigger: AutoSaveTrigger) -> Bool {
        switch (mode, trigger) {
        case ("afterDelay", .delay), ("onFocusChange", .blur), ("onFocusChange", .window), ("onWindowChange", .window): true
        default: false
        }
    }
}

enum SaveOutcome: Equatable {
    case saved(Double)
    case conflict
    case failed(String)

    static let failedKey = "files.edit.err.failed"
    static let busyKey = "files.edit.err.busy"
    static let missingKey = "files.edit.err.missing"
    static let deniedKey = "files.edit.err.denied"

    static func parse(_ reply: Result<JSONValue, ChannelError>) -> SaveOutcome {
        guard case .success(let v) = reply else { return .failed(failedKey) }
        if v["ok"]?.bool == true, let mtime = v["mtimeMs"]?.number { return .saved(mtime) }
        return switch v["error"]?.string {
        case "conflict": .conflict
        case "denied": .failed(deniedKey)
        case "missing": .failed(missingKey)
        case "too-large": .failed("files.edit.err.large")
        case "encoding": .failed("files.edit.err.encoding")
        case "busy": .failed(busyKey)
        default: .failed(failedKey)
        }
    }
}

enum DiskRead: Equatable {
    case view(EditorDiskView)
    case missing
    case unreadable(String)

    static func parse(_ reply: Result<JSONValue, ChannelError>) -> DiskRead {
        guard case .success(let v) = reply, let view = EditorDiskView.parse(v) else { return .unreadable(SaveOutcome.failedKey) }
        return switch view.kind {
        case "missing": .missing
        case "denied": .unreadable(SaveOutcome.deniedKey)
        default: .view(view)
        }
    }
}

enum EditGate {
    static func key(_ view: EditorDiskView) -> String? {
        if view.kind == "too-large" { return "files.edit.block.large" }
        return switch EditorRules.block(view) {
        case .large: "files.edit.block.large"
        case .lines: "files.edit.block.lines"
        case .encoding: "files.edit.block.encoding"
        case .kind: "files.edit.block.kind"
        case .unavailable: "files.edit.block.unavailable"
        case nil: nil
        }
    }

    static func open(_ reply: Result<JSONValue, ChannelError>) -> Result<EditorDiskView, EditRefusal> {
        guard case .success = reply else { return .failure(EditRefusal(key: "files.edit.block.unavailable")) }
        switch DiskRead.parse(reply) {
        case .missing: return .failure(EditRefusal(key: SaveOutcome.missingKey))
        case .unreadable(let key): return .failure(EditRefusal(key: key == SaveOutcome.failedKey ? "files.edit.block.kind" : key))
        case .view(let view):
            if let key = key(view) { return .failure(EditRefusal(key: key)) }
            return .success(view)
        }
    }
}

struct EditRefusal: Error, Equatable {
    var key: String
}

enum EditArgs {
    static func save(_ path: String, _ text: String, mtime: Double?, auto: Bool) -> [JSONValue] {
        var o: [String: JSONValue] = ["path": .string(path), "text": .string(text)]
        if let mtime { o["expectedMtime"] = .number(mtime) }
        if auto { o["auto"] = .bool(true) }
        return [.object(o)]
    }

    static func create(root: String, path: String) -> [JSONValue] {
        let p = path as NSString
        return [.object([
            "root": .string(root), "parent": .string(p.deletingLastPathComponent), "name": .string(p.lastPathComponent), "kind": .string("file"),
        ])]
    }

    static func touches(_ payload: JSONValue, _ path: String) -> Bool {
        func name(_ p: String) -> String { (p as NSString).lastPathComponent.lowercased() }
        guard let paths = payload["paths"]?.array, !paths.isEmpty else { return true }
        return paths.contains { $0.string.map(name) == name(path) }
    }
}
