import Foundation

public struct KitTreeNode: Identifiable, Equatable, Sendable {
    public var id: String
    public var title: String
    public var icon: Icon?
    public var children: [KitTreeNode]?

    public init(_ id: String, _ title: String, icon: Icon? = nil, children: [KitTreeNode]? = nil) {
        self.id = id
        self.title = title
        self.icon = icon
        self.children = children
    }

    public var isBranch: Bool { children != nil }
}

public enum TreeKey: Sendable, Equatable {
    case up, down, left, right, home, end
}

public enum TreeEffect: Sendable, Equatable {
    case select(String)
    case expand(String)
    case collapse(String)
}

public struct TreeRow: Equatable, Sendable {
    public var node: KitTreeNode
    public var depth: Int
    public var parent: String?
}

public struct TreeModel: Sendable, Equatable {
    public var roots: [KitTreeNode]
    public var expanded: Set<String>
    public var selected: String?

    public init(roots: [KitTreeNode], expanded: Set<String> = [], selected: String? = nil) {
        self.roots = roots
        self.expanded = expanded
        self.selected = selected
    }

    public var rows: [TreeRow] {
        var out: [TreeRow] = []
        func walk(_ nodes: [KitTreeNode], _ depth: Int, _ parent: String?) {
            for n in nodes {
                out.append(TreeRow(node: n, depth: depth, parent: parent))
                if let kids = n.children, expanded.contains(n.id) { walk(kids, depth + 1, n.id) }
            }
        }
        walk(roots, 0, nil)
        return out
    }

    public func key(_ key: TreeKey) -> TreeEffect? {
        let rows = self.rows
        guard !rows.isEmpty else { return nil }
        let at = selected.flatMap { id in rows.firstIndex { $0.node.id == id } }
        switch key {
        case .down: return .select(rows[at.map { min($0 + 1, rows.count - 1) } ?? 0].node.id)
        case .up: return .select(rows[at.map { max($0 - 1, 0) } ?? 0].node.id)
        case .home: return .select(rows[0].node.id)
        case .end: return .select(rows[rows.count - 1].node.id)
        case .right:
            guard let at else { return .select(rows[0].node.id) }
            let row = rows[at]
            guard row.node.isBranch else { return nil }
            if !expanded.contains(row.node.id) { return .expand(row.node.id) }
            return at + 1 < rows.count && rows[at + 1].parent == row.node.id ? .select(rows[at + 1].node.id) : nil
        case .left:
            guard let at else { return nil }
            let row = rows[at]
            if row.node.isBranch, expanded.contains(row.node.id) { return .collapse(row.node.id) }
            return row.parent.map { .select($0) }
        }
    }

    public mutating func apply(_ effect: TreeEffect) {
        switch effect {
        case .select(let id): selected = id
        case .expand(let id): expanded.insert(id)
        case .collapse(let id): expanded.remove(id)
        }
    }
}
