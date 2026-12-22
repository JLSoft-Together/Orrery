import Foundation

public struct Checkpoint: Sendable, Equatable, Identifiable {
    public var id: String
    public var at: Double
    public var label: String

    public init(id: String, at: Double, label: String) {
        self.id = id
        self.at = at
        self.label = label
    }

    public static func parse(_ v: JSONValue) -> Checkpoint? {
        v["id"]?.string.map { Checkpoint(id: $0, at: v["at"]?.number ?? 0, label: v["label"]?.string ?? "") }
    }
}

public struct CheckpointFile: Sendable, Equatable, Identifiable {
    public var path: String
    public var status: String
    public var added: Int?
    public var removed: Int?
    public var id: String { path }

    public static func parse(_ v: JSONValue) -> CheckpointFile? {
        v["path"]?.string.map {
            CheckpointFile(path: $0, status: v["status"]?.string ?? "M", added: v["added"]?.number.map { Int($0) }, removed: v["removed"]?.number.map { Int($0) })
        }
    }
}

public struct CheckpointLabel: Sendable, Equatable {
    public var kind: String
    public var title: String
    public var terminalId: String?

    public static func parse(_ label: String) -> CheckpointLabel {
        if let l = turn(label) { return l }
        guard let i = label.firstIndex(of: ":") else { return CheckpointLabel(kind: label, title: "", terminalId: nil) }
        return CheckpointLabel(kind: String(label[..<i]), title: String(label[label.index(after: i)...]), terminalId: nil)
    }

    private static func turn(_ label: String) -> CheckpointLabel? {
        guard let kind = ["before", "after"].first(where: { label.hasPrefix($0) }) else { return nil }
        let rest = label.dropFirst(kind.count)
        if rest.hasPrefix("@") {
            let body = rest.dropFirst()
            guard let i = body.firstIndex(of: ":") else { return nil }
            let id = String(body[..<i])
            return CheckpointLabel(kind: kind, title: String(body[body.index(after: i)...]), terminalId: id.isEmpty ? nil : id.removingPercentEncoding ?? id)
        }
        guard rest.hasPrefix(":") else { return nil }
        return CheckpointLabel(kind: kind, title: String(rest.dropFirst()), terminalId: nil)
    }
}

public struct CheckpointPair: Sendable, Equatable {
    public var before: Checkpoint
    public var after: Checkpoint

    public static func turn(_ list: [Checkpoint], id: String) -> CheckpointPair? {
        guard let i = list.firstIndex(where: { $0.id == id }) else { return nil }
        let me = list[i]
        switch CheckpointLabel.parse(me.label).kind {
        case "after":
            for c in list[(i + 1)...] {
                switch CheckpointLabel.parse(c.label).kind {
                case "before": return CheckpointPair(before: c, after: me)
                case "after": return nil
                default: continue
                }
            }
        case "before":
            for c in list[..<i].reversed() {
                switch CheckpointLabel.parse(c.label).kind {
                case "after": return CheckpointPair(before: me, after: c)
                case "before": return nil
                default: continue
                }
            }
        default:
            break
        }
        return nil
    }
}
