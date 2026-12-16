import Foundation

public enum RailFilter {
    public static let debounce: Duration = .milliseconds(80)

    public static func fold(_ text: String) -> String {
        text.folding(options: [.diacriticInsensitive, .caseInsensitive], locale: nil).replacingOccurrences(of: "đ", with: "d")
    }

    public static func tokens(_ query: String) -> [String] {
        fold(query).split(whereSeparator: { $0 == " " || $0 == "\t" }).map(String.init)
    }

    public static func matches(_ tokens: [String], _ fields: [String]) -> Bool {
        guard !tokens.isEmpty else { return true }
        let hay = fold(fields.joined(separator: " "))
        return tokens.allSatisfy { hay.contains($0) }
    }

    public static func apply(_ tree: RailTree, query: String) -> RailTree {
        let t = tokens(query)
        guard !t.isEmpty else { return tree }
        var out = tree
        out.machines = tree.machines.compactMap { m in
            var m = m
            m.projects = m.projects.compactMap { p in
                var p = p
                if matches(t, [p.name]) { return p }
                p.worktrees = p.worktrees.compactMap { w in
                    var w = w
                    if matches(t, [p.name, w.name]) { return w }
                    w.sessions = w.sessions.filter { matches(t, [p.name, w.name, $0.title]) }
                    return w.sessions.isEmpty ? nil : w
                }
                return p.worktrees.isEmpty ? nil : p
            }
            return m.projects.isEmpty ? nil : m
        }
        return out
    }

    public static func sessionCount(_ tree: RailTree) -> Int {
        tree.machines.reduce(0) { $0 + $1.sessionCount }
    }
}

public enum RailProjectOrder {
    public static let key = "ccm.mac.rail.projects.v1"
    public static let limit = 200

    public static func id(machine: RailMachineNode, project: RailProjectNode) -> String {
        "p:\(machine.isLocal ? "" : "\(machine.id)|")\(project.id)"
    }

    public static func apply(_ tree: RailTree, order: [String]) -> RailTree {
        guard !order.isEmpty else { return tree }
        let rank = Dictionary(order.enumerated().map { ($0.element, $0.offset) }, uniquingKeysWith: { a, _ in a })
        var out = tree
        for mi in out.machines.indices {
            let m = out.machines[mi]
            let base = Dictionary(m.projects.enumerated().map { ($0.element.id, $0.offset) }, uniquingKeysWith: { a, _ in a })
            out.machines[mi].projects.sort { a, b in
                let ra = rank[id(machine: m, project: a)] ?? Int.max
                let rb = rank[id(machine: m, project: b)] ?? Int.max
                if ra != rb { return ra < rb }
                return (base[a.id] ?? 0) < (base[b.id] ?? 0)
            }
        }
        return out
    }

    public static func moved(_ order: [String], visible: [String], source: String, target: String) -> [String]? {
        guard source != target, visible.contains(source), visible.contains(target) else { return nil }
        var list = visible
        list.removeAll { $0 == source }
        guard let at = list.firstIndex(of: target) else { return nil }
        let from = visible.firstIndex(of: source) ?? 0
        let to = visible.firstIndex(of: target) ?? 0
        list.insert(source, at: from < to ? at + 1 : at)
        let rest = order.filter { !list.contains($0) }
        return Array((list + rest).prefix(limit))
    }

    public static func shifted(visible: [String], id: String, by delta: Int) -> [String]? {
        guard let i = visible.firstIndex(of: id) else { return nil }
        let j = i + delta
        guard visible.indices.contains(j) else { return nil }
        var list = visible
        list.swapAt(i, j)
        return list
    }
}
