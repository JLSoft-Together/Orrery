import Foundation
import OrreryBridge
import OrreryUI

public struct AgentMove: Sendable, Equatable {
    public var target: String
    public var backup: String
    public var phase: String
    public var originalDeleted: Bool
}

public enum AgentStanding: String, Sendable {
    case missing, inPlace, moved, linked, interrupted, unfinished
}

public enum AgentOp: String, Sendable, CaseIterable {
    case scan, clean, strip, move, undo, delete, discard

    var channel: String {
        self == .delete ? "ccm:agentdata-delete-original" : "ccm:agentdata-\(rawValue)"
    }

    var progressOp: String { self == .discard ? "delete" : rawValue }
}

public struct AgentPlaceData: Sendable, Equatable, Identifiable {
    public var agent: String
    public var root: String
    public var exists: Bool
    public var linkTarget: String?
    public var moved: AgentMove?
    public var id: String { agent }

    public var standing: AgentStanding {
        switch moved?.phase {
        case "linked": .moved
        case "interrupted": .interrupted
        case .some: .unfinished
        case nil: linkTarget != nil ? .linked : exists ? .inPlace : .missing
        }
    }

    public func allows(_ op: AgentOp) -> Bool {
        switch op {
        case .scan: true
        case .clean: exists && linkTarget == nil
        case .strip: agent == "claude" && exists
        case .move: standing == .inPlace
        case .undo: standing == .moved && linkTarget != nil
        case .delete: standing == .moved && moved?.originalDeleted == false
        case .discard: standing == .interrupted
        }
    }
}

public struct AgentState: Sendable, Equatable {
    public var places: [AgentPlaceData]
    public var claudeApp: String?
    public var busy: String?
    public var recovered: [String]
}

public struct AgentGroup: Sendable, Equatable, Identifiable {
    public var id: String
    public var kind: String
    public var cleanable: Bool
    public var idleOnly: Bool
    public var files: Double
    public var bytes: Double
}

public struct AgentRoot: Sendable, Equatable {
    public var agent: String
    public var exists: Bool
    public var files: Double
    public var bytes: Double
    public var groups: [AgentGroup]
}

public struct AgentProgress: Sendable, Equatable {
    public var op: String
    public var bytes: Double
    public var total: Double?
    public var phase: String?

    public var fraction: Double? {
        guard let total, total > 0 else { return nil }
        return min(max(bytes / total, 0), 1)
    }
}

public enum AgentText {
    public static let ages = [0, 7, 30, 90]
    public static let stripAges = [30, 60, 90]
    static let groups: Set<String> = [
        "transcripts", "liveSessions", "promptHistory", "checkpoints", "notes", "debugLogs", "shellSnapshots", "appCache", "plugins", "extensions",
        "settings", "credentials", "rollouts", "threads", "generatedImages", "codexLogs", "logDb", "codexCache", "codexTemp", "codexPrograms",
        "codexExtensions", "codexSettings", "codexCredentials", "unknown", "desktopApp",
    ]
    static let kinds: Set<String> = ["history", "cache", "program", "config"]
    static let phases: Set<String> = ["scan", "clean", "strip", "move", "undo", "delete", "copy", "verify", "switch", "check", "rewrite"]
    static let errors: Set<String> = [
        "running", "cancelled", "nothing", "not-local", "no-space", "target-exists", "target-inside", "verify-failed", "locked", "already-moved",
        "not-moved", "not-found", "busy", "invalid",
    ]

    public static func group(_ id: String) -> String { groups.contains(id) ? L.s("m7.agent.group.\(id)") : id }
    public static func kind(_ kind: String) -> String { L.s("m7.agent.kind.\(kinds.contains(kind) ? kind : "unknown")") }
    public static func phase(_ phase: String) -> String { L.s("m7.agent.phase.\(phases.contains(phase) ? phase : "other")") }
    public static func name(_ agent: String) -> String { L.s("m7.agent.name.\(agent == "claude" || agent == "codex" ? agent : "claudeApp")") }

    static func failure(_ op: AgentOp, _ v: JSONValue, stopped: Bool) -> String {
        let code = v["error"]?.string ?? "failed"
        let files = "\(Int(ToolParse.num(v["files"])))"
        let size = DiskFormat.size(ToolParse.num(v["bytes"]))
        let hasStopText = [AgentOp.clean, .strip, .delete, .discard].contains(op)
        if stopped && hasStopText && (code == "cancelled" || (code == "failed" && op == .strip)) { return L.s("m7.agent.stopped.\(op.rawValue)") }
        if code == "failed" && op == .delete { return L.f("m7.agent.err.deleteFailed", files, size) }
        if code == "failed" && op == .strip { return L.s("m7.agent.err.stripFailed") }
        if code == "running" { return L.s("m7.agent.err.running") }
        if code == "target-exists" { return L.f("m7.agent.err.target-exists", ToolParse.str(v["path"])) }
        return L.s("m7.agent.err.\(errors.contains(code) ? code : "failed")")
    }

    static func success(_ op: AgentOp, _ v: JSONValue) -> String {
        let files = "\(Int(ToolParse.num(v["files"])))"
        let size = DiskFormat.size(ToolParse.num(v["bytes"]))
        let path = ToolParse.str(v["path"])
        switch op {
        case .clean: return L.f("m7.agent.done.clean", files, size)
        case .strip: return L.f("m7.agent.done.strip", files, size, path)
        case .move: return L.f("m7.agent.done.move", path)
        case .undo: return L.f("m7.agent.done.undo", path)
        case .delete: return L.f("m7.agent.done.delete", size)
        case .discard, .scan: return L.s("m7.agent.done.discard")
        }
    }

    static func procs(_ v: JSONValue) -> [String] {
        ToolParse.list(v["procs"]).map { "\($0["name"]?.string ?? "?") (\(Int(ToolParse.num($0["pid"]))))" }
    }

    static func parseState(_ v: JSONValue) -> AgentState? {
        guard v["places"]?.array != nil else { return nil }
        return AgentState(
            places: ToolParse.list(v["places"]).compactMap { p in
                guard let agent = p["agent"]?.string else { return nil }
                let move = p["move"].flatMap { m -> AgentMove? in
                    guard m.object != nil else { return nil }
                    return AgentMove(target: ToolParse.str(m["target"]), backup: ToolParse.str(m["backup"]), phase: ToolParse.str(m["phase"]), originalDeleted: ToolParse.flag(m["originalDeleted"]))
                }
                return AgentPlaceData(agent: agent, root: ToolParse.str(p["root"]), exists: ToolParse.flag(p["exists"]), linkTarget: p["linkTarget"]?.string, moved: move)
            },
            claudeApp: v["claudeApp"]?.string, busy: v["busy"]?.string, recovered: ToolParse.list(v["recovered"]).compactMap(\.string)
        )
    }

    static func parseRoots(_ v: JSONValue) -> [AgentRoot]? {
        v.array?.compactMap { r in
            guard let agent = r["agent"]?.string else { return nil }
            return AgentRoot(
                agent: agent, exists: ToolParse.flag(r["exists"]), files: ToolParse.num(r["files"]), bytes: ToolParse.num(r["bytes"]),
                groups: ToolParse.list(r["groups"]).compactMap { g in
                    g["id"]?.string.map {
                        AgentGroup(id: $0, kind: ToolParse.str(g["kind"]), cleanable: ToolParse.flag(g["cleanable"]), idleOnly: ToolParse.flag(g["idleOnly"]), files: ToolParse.num(g["files"]), bytes: ToolParse.num(g["bytes"]))
                    }
                }
            )
        }
    }

    static func parseProgress(_ v: JSONValue) -> AgentProgress? {
        v["op"]?.string.map { AgentProgress(op: $0, bytes: ToolParse.num(v["bytes"]), total: v["totalBytes"]?.number, phase: v["phase"]?.string) }
    }
}
