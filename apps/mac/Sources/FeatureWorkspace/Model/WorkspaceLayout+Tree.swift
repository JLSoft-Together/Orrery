import Foundation
import OrreryBridge

extension WorkspaceLayout {
    mutating func attach(_ g: PaneGroup, after id: String?, row: Bool = true) {
        if let id, let i = index(ofGroup: id) { groups.insert(g, at: i + 1) } else { groups.append(g) }
        guard let t = tree else {
            tree = .leaf(g.id)
            return
        }
        let anchor = id.flatMap { t.leaves.contains($0) ? $0 : nil } ?? t.leaves.last
        tree = anchor.map { t.splitting($0, adding: g.id, row: row) } ?? .leaf(g.id)
    }

    func projectKey(_ g: PaneGroup) -> String { g.active?.cwd ?? "~" }

    mutating func settleFrames() {
        guard let t = tree, groups.count > 1 else { return }
        var projects: [String: String] = [:]
        for g in groups { projects[g.id] = projectKey(g) }
        let next = t.settled(projects: projects)
        if next != t { tree = next }
    }

    mutating func syncOrder() {
        guard let t = tree else { return }
        let order = t.leaves
        groups.sort { (order.firstIndex(of: $0.id) ?? .max) < (order.firstIndex(of: $1.id) ?? .max) }
    }

    public var hasFrames: Bool { !(tree?.frames.isEmpty ?? true) }

    public mutating func setRatio(_ ratio: Double, at path: String) {
        guard let t = tree else { return }
        let next = t.setting(ratio: ratio, at: path)
        if next != t { tree = next }
    }

    public mutating func equalize() {
        tree = tree?.evened
    }

    @discardableResult
    public mutating func applyPreset(_ preset: WsPreset) -> Bool {
        guard let t = tree, t.presetAllowed, preset != .one else { return false }
        guard let next = WsTree.preset(preset, keys: t.leaves, focus: focusedGroupId) else { return false }
        tree = next
        syncOrder()
        return true
    }

    @discardableResult
    public mutating func moveGroup(_ src: String, onto target: String, edge: WsEdge) -> Bool {
        guard let t = tree, src != target, index(ofGroup: src) != nil, index(ofGroup: target) != nil else { return false }
        let next = t.moving(src, onto: target, edge: edge)
        guard next != t else { return false }
        tree = next
        syncOrder()
        settleFrames()
        return true
    }

    @discardableResult
    public mutating func swapGroups(_ a: String, _ b: String) -> Bool {
        guard let t = tree, a != b, index(ofGroup: a) != nil, index(ofGroup: b) != nil else { return false }
        let next = t.swapping(a, b)
        guard next != t else { return false }
        tree = next
        syncOrder()
        settleFrames()
        return true
    }

    public mutating func focusNeighbor(_ dir: WsDir) {
        guard let from = focusedGroup?.id, let to = tree?.neighbor(of: from, dir) else { return }
        focus(group: to)
    }

    @discardableResult
    public mutating func swapNeighbor(_ dir: WsDir) -> Bool {
        guard let from = focusedGroup?.id, let to = tree?.neighbor(of: from, dir) else { return false }
        return swapGroups(from, to)
    }

    mutating func restoreTree(_ t: WsTree) {
        let live = Set(groups.map(\.id))
        guard Set(t.leaves) == live else { return }
        tree = t
        syncOrder()
    }

    func rowTree(ids: [String], weights: [Double]) -> WsTree? {
        guard let first = ids.first else { return nil }
        var t = WsTree.leaf(first)
        guard ids.count > 1 else { return t }
        for i in 1..<ids.count { t = t.splitting(ids[i - 1], adding: ids[i], row: true) }
        var remaining = weights.reduce(0, +)
        var path = ""
        for i in 0..<(ids.count - 1) {
            let w = weights[i]
            if remaining > 0 { t = t.setting(ratio: w / remaining, at: path) }
            remaining -= w
            path += "b"
        }
        return t
    }
}

extension WorkspaceLayout {
    public mutating func toggleFold(_ project: String) {
        guard let t = tree, let f = t.frames.first(where: { $0.project == project }) else { return }
        if !f.folded, !t.frames.contains(where: { !$0.folded && $0.project != project }) { return }
        let next = t.setting(frame: project, name: f.name, tone: f.tone, folded: !f.folded)
        tree = next
        if !f.folded, let focus = focusedGroupId, f.keys.contains(focus) {
            let visible = next.frames.filter { !$0.folded }.flatMap(\.keys)
            if let to = visible.first ?? groups.first(where: { !f.keys.contains($0.id) })?.id { focusedGroupId = to }
        }
    }

    public mutating func setFrame(_ project: String, name: String?, tone: Int?) {
        guard let t = tree, let f = t.frames.first(where: { $0.project == project }) else { return }
        let clean = name?.trimmingCharacters(in: .whitespacesAndNewlines)
        tree = t.setting(frame: project, name: (clean?.isEmpty ?? true) ? nil : clean, tone: tone.map(Double.init), folded: f.folded)
    }
}
