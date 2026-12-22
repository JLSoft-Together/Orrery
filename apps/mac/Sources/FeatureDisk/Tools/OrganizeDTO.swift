import Foundation
import OrreryBridge
import OrreryUI

public struct OrgSource: Sendable, Equatable, Identifiable {
    public var path: String
    public var label: String
    public var ok: Bool
    public var reason: String?
    public var id: String { path }
}

public struct OrgRule: Sendable, Equatable {
    public var kind: String
    public var value: String
    public var folder: String
}

public struct OrgRun: Sendable, Equatable, Identifiable {
    public var id: String
    public var at: Double
    public var source: String
    public var moved: Double
    public var bytes: Double
    public var undone: Bool
    public var auto: Bool
}

public struct OrgState: Sendable, Equatable {
    public var sources: [OrgSource]
    public var source: String
    public var mode: String
    public var kinds: [String]
    public var rules: [OrgRule]
    public var auto: Bool
    public var runs: [OrgRun]
}

public struct OrgPlanItem: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var folder: String
    public var target: String
    public var size: Double
}

public struct OrgPlan: Sendable, Equatable {
    public var id: String
    public var source: String
    public var items: [OrgPlanItem]
    public var skipped: Int
    public var error: String?

    public func kept(_ excluded: Set<String>) -> [OrgPlanItem] { items.filter { !excluded.contains($0.id) } }
}

public struct OrgJunkItem: Sendable, Equatable, Identifiable {
    public var path: String
    public var state: String
    public var target: String?
    public var id: String { path }
}

public struct OrgJunk: Sendable, Equatable {
    public var indexed: Bool
    public var truncated: Bool
    public var items: [OrgJunkItem]
}

public struct OrgIssue: Sendable, Equatable {
    public var name: String
    public var reason: String
}

public enum OrgTicket: Sendable, Equatable {
    case run(plan: String, excluded: Set<String>)
    case undo(run: String)
    case auto(sources: [String], mode: String, kinds: [String], rules: [OrgRule])

    static func auto(_ s: OrgState) -> OrgTicket {
        .auto(sources: s.sources.map(\.path), mode: s.mode, kinds: s.kinds, rules: s.rules)
    }

    func holds(state: OrgState?, plan: OrgPlan?, excluded: Set<String>) -> Bool {
        switch self {
        case .run(let id, let before): plan?.id == id && before == excluded
        case .undo(let run): state?.runs.contains { $0.id == run && !$0.undone } ?? false
        case .auto: state.map { !$0.auto && OrgTicket.auto($0) == self } ?? false
        }
    }
}

public enum OrgSpec {
    public static let modes = ["type", "month"]
    public static let kinds = ["image", "video", "audio", "doc", "archive", "installer", "code", "other"]
    public static let ruleKinds = ["ext", "name", "size"]
    public static let maxRules = 30
    static let errors: Set<String> = [
        "unknown", "expired", "empty", "changed", "missing", "unreadable", "protected", "root", "system", "link", "notdir", "limit", "done",
    ]

    public static func errorText(_ code: String) -> String {
        L.s("m7.org.err.\(errors.contains(code) ? code : "other")")
    }

    static func issueText(_ code: String) -> String {
        code == "recent" || code == "occupied" ? L.s("m7.org.reason.\(code)") : DiskReason.text(code)
    }

    static func toggleKind(_ list: [String], _ kind: String) -> [String] {
        kinds.filter { list.contains($0) != ($0 == kind) }
    }

    private static func reserved(_ folder: String) -> Bool {
        let stem = folder.lowercased().split(separator: ".", omittingEmptySubsequences: false).first.map(String.init) ?? ""
        if ["con", "prn", "aux", "nul"].contains(stem) { return true }
        return (stem.hasPrefix("com") || stem.hasPrefix("lpt")) && stem.count == 4 && (stem.last?.isNumber ?? false)
    }

    public static func valid(_ rule: OrgRule) -> Bool {
        let folder = rule.folder.trimmingCharacters(in: .whitespacesAndNewlines)
        let bad = folder.unicodeScalars.contains { "<>:\"/\\|?*".unicodeScalars.contains($0) || $0.value < 0x20 }
        if folder.isEmpty || folder.utf16.count > 64 || bad || folder.hasSuffix(".") || reserved(folder) { return false }
        let value = rule.value.trimmingCharacters(in: .whitespacesAndNewlines)
        switch rule.kind {
        case "ext":
            var ext = Substring(value)
            if ext.hasPrefix("*") { ext = ext.dropFirst() }
            if ext.hasPrefix(".") { ext = ext.dropFirst() }
            return (1...16).contains(ext.utf8.count) && ext.utf8.allSatisfy { c in
                (c >= 48 && c <= 57) || (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || c == 95 || c == 33 || c == 45
            }
        case "name": return !value.isEmpty && value.utf16.count <= 64
        case "size":
            guard let mb = Double(value) else { return false }
            return mb.isFinite && mb > 0 && mb <= 10_000_000
        default: return false
        }
    }

    static func parseState(_ v: JSONValue) -> OrgState? {
        let v = v["state"] ?? v
        guard let s = v["settings"] else { return nil }
        return OrgState(
            sources: ToolParse.list(v["sources"]).compactMap { x in
                x["path"]?.string.map { OrgSource(path: $0, label: ToolParse.str(x["label"]), ok: ToolParse.flag(x["ok"]), reason: x["reason"]?.string) }
            },
            source: ToolParse.str(s["source"]), mode: s["mode"]?.string ?? "type",
            kinds: ToolParse.list(s["kinds"]).compactMap(\.string),
            rules: ToolParse.list(s["rules"]).map { OrgRule(kind: ToolParse.str($0["kind"]), value: ToolParse.str($0["value"]), folder: ToolParse.str($0["folder"])) },
            auto: ToolParse.flag(s["auto"]),
            runs: ToolParse.list(v["runs"]).compactMap { r in
                r["id"]?.string.map {
                    OrgRun(
                        id: $0, at: ToolParse.num(r["at"]), source: ToolParse.str(r["source"]), moved: ToolParse.num(r["moved"]),
                        bytes: ToolParse.num(r["bytes"]), undone: ToolParse.flag(r["undone"]), auto: ToolParse.flag(r["auto"])
                    )
                }
            }
        )
    }

    static func parsePlan(_ v: JSONValue) -> OrgPlan {
        OrgPlan(
            id: ToolParse.str(v["id"]), source: ToolParse.str(v["source"]),
            items: ToolParse.list(v["items"]).compactMap { i in
                i["id"]?.string.map {
                    OrgPlanItem(id: $0, name: ToolParse.str(i["name"]), folder: ToolParse.str(i["folder"]), target: ToolParse.str(i["target"]), size: ToolParse.num(i["size"]))
                }
            },
            skipped: ToolParse.list(v["skipped"]).count, error: v["error"]?.string
        )
    }

    static func parseJunk(_ v: JSONValue) -> OrgJunk {
        OrgJunk(
            indexed: ToolParse.flag(v["indexed"]), truncated: ToolParse.flag(v["truncated"]),
            items: ToolParse.list(v["items"]).compactMap { i in
                i["path"]?.string.map { OrgJunkItem(path: $0, state: ToolParse.str(i["state"]), target: i["target"]?.string) }
            }
        )
    }

    static func parseIssues(_ v: JSONValue?) -> [OrgIssue] {
        ToolParse.list(v).map { OrgIssue(name: ToolParse.str($0["name"]), reason: ToolParse.str($0["reason"])) }
    }
}
