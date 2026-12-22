import Foundation
import Observation
import OrreryBridge
import OrreryUI

public struct ToolItem: Sendable, Equatable {
    public var id: String
    public var size: Double
}

public struct ToolSelection: Sendable, Equatable {
    public private(set) var picks: [String: Double] = [:]

    public init() {}

    public var ids: [String] { picks.keys.sorted() }
    public var count: Int { picks.count }
    public var isEmpty: Bool { picks.isEmpty }
    public var bytes: Double { picks.values.reduce(0, +) }

    public func contains(_ id: String) -> Bool { picks[id] != nil }

    public mutating func toggle(_ id: String, size: Double) {
        if picks.removeValue(forKey: id) == nil { picks[id] = size }
    }

    public mutating func clear() { picks = [:] }

    public mutating func remove(_ ids: [String]) {
        for id in ids { picks[id] = nil }
    }

    public mutating func verify(_ visible: [ToolItem]) -> Bool {
        let now = Dictionary(visible.map { ($0.id, $0.size) }, uniquingKeysWith: { a, _ in a })
        let stale = picks.filter { now[$0.key] != $0.value }.map(\.key)
        remove(stale)
        return stale.isEmpty
    }
}

public enum ToolNotice: Sendable, Equatable {
    case info(String)
    case warning(String)
    case error(String)

    public var text: String {
        switch self {
        case .info(let t), .warning(let t), .error(let t): t
        }
    }

    public static var cancelled: ToolNotice { .info(L.s("m6.cancelled")) }
    public static var listChanged: ToolNotice { .warning(L.s("m6.listChanged")) }

    public static func channel(_ e: ChannelError) -> ToolNotice {
        .error([L.s(e.key), e.detail].filter { !$0.isEmpty }.joined(separator: " "))
    }

    public static func code(_ code: String) -> ToolNotice {
        .error(L.f("m6.failed", DiskReason.text(code)))
    }
}

public enum DiskReason {
    static let known: Set<String> = [
        "busy", "invalid", "ENOENT", "EACCES", "EPERM", "EBUSY", "changed", "protected", "outside", "expired", "unknown", "blocked", "failed",
        "cancelled", "gone", "locked", "missing", "space", "target", "same", "network", "notLink", "targetMissing", "leftover", "pending",
        "link", "moved", "notDir", "guard", "self", "unsupported", "open", "run", "server", "app", "browser", "system", "parent", "restore",
        "linkCheck", "not-indexed", "unparsable",
    ]

    public static func text(_ raw: String) -> String {
        let parts = raw.split(separator: ":", maxSplits: 2).map(String.init)
        if parts.first == "locked", parts.count > 1 { return L.f("m6.reason.lockedBy", text(parts[1])) }
        if parts.first == "skipped", parts.count > 1 { return L.f("m6.reason.skipped", Int(parts[1]) ?? 0) }
        if parts.first == "some", parts.count > 2 { return L.f("m6.reason.some", Int(parts[1]) ?? 0, text(parts[2])) }
        if parts.first == "verify", parts.count > 1 { return L.f("m6.reason.verify", parts.dropFirst().joined(separator: ":")) }
        return known.contains(raw) ? L.s("m6.reason.\(raw)") : raw
    }
}

enum ToolParse {
    static func str(_ v: JSONValue?) -> String { v?.string ?? "" }
    static func num(_ v: JSONValue?) -> Double { v?.number ?? 0 }
    static func flag(_ v: JSONValue?) -> Bool { v?.bool ?? false }
    static func list(_ v: JSONValue?) -> [JSONValue] { v?.array ?? [] }
    static func strings(_ paths: [String]) -> JSONValue { .array(paths.map { .string($0) }) }
}

@MainActor
@Observable
public final class DiskOutcome {
    public private(set) var result: DiskDeleteResult?

    public init() {}

    public func apply(_ reply: Result<JSONValue, ChannelError>) -> (done: [String], notice: ToolNotice?) {
        switch reply {
        case .failure(let e):
            return ([], .channel(e))
        case .success(let v):
            guard v.object != nil else { return ([], .code("unknown")) }
            let res = DiskDTO.delete(v)
            if res.cancelled && res.done.isEmpty && res.failed.isEmpty { return ([], .cancelled) }
            result = res
            return (res.done.map(\.path), res.cancelled ? .cancelled : nil)
        }
    }

    public func clear() { result = nil }
}
