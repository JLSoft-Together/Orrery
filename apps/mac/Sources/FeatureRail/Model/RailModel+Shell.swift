import Foundation
import OrreryBridge
import OrreryUI

extension RailModel {
    public static let restoreKey = "ccm.mac.rail.restore.v1"

    public var filtering: Bool { !RailFilter.tokens(filter).isEmpty }

    public var filteredCount: Int { RailFilter.sessionCount(shown) }

    public func setFilterDraft(_ text: String) {
        filterDraft = text
        filterTask?.cancel()
        if RailFilter.tokens(text).isEmpty {
            commitFilter()
            return
        }
        filterTask = Task { [weak self] in
            try? await Task.sleep(for: RailFilter.debounce)
            guard !Task.isCancelled else { return }
            self?.commitFilter()
        }
    }

    public func commitFilter() {
        guard filter != filterDraft else { return }
        filter = filterDraft
        reflatten()
    }

    public func clearFilter() {
        filterTask?.cancel()
        filterDraft = ""
        commitFilter()
    }

    public func focusFilter() {
        filterFocus += 1
    }

    var shown: RailTree { filtering ? RailFilter.apply(tree, query: filter) : tree }

    func reflatten() {
        let t = RailProjectOrder.apply(shown, order: projectOrder)
        rows = RailFlatten.rows(t, collapsed: filtering ? [] : collapsed)
        iconRows = RailIcons.rows(t, collapsed: filtering ? [] : collapsed)
    }

    var visibleProjectIds: [String] {
        RailProjectOrder.apply(tree, order: projectOrder).machines.flatMap { m in m.projects.map { RailProjectOrder.id(machine: m, project: $0) } }
    }

    public func moveProject(_ source: String, onto target: String) {
        guard let next = RailProjectOrder.moved(projectOrder, visible: visibleProjectIds, source: source, target: target) else { return }
        setProjectOrder(next)
    }

    public func shiftProject(_ id: String, by delta: Int) {
        guard let next = RailProjectOrder.shifted(visible: visibleProjectIds, id: id, by: delta) else { return }
        setProjectOrder(next + projectOrder.filter { !next.contains($0) })
    }

    public func canShiftProject(_ id: String, by delta: Int) -> Bool {
        let list = visibleProjectIds
        guard let i = list.firstIndex(of: id) else { return false }
        return list.indices.contains(i + delta)
    }

    public func foldProjects(machine id: String, _ fold: Bool) {
        for m in tree.machines where m.id == id {
            for p in m.projects {
                let key = RailProjectOrder.id(machine: m, project: p)
                if collapsed.contains(key) != fold { toggle(key) }
            }
        }
    }

    public func projectId(of ref: SessionRef) -> String? {
        for m in tree.machines where m.id == ref.machine {
            for p in m.projects where p.worktrees.contains(where: { $0.sessions.contains { $0.id == ref.id } }) {
                return RailProjectOrder.id(machine: m, project: p)
            }
        }
        return nil
    }

    public func dropVerdict(source: SessionRef, target: SessionRef) -> RailPinDrop.Verdict {
        let same = projectId(of: source).map { $0 == projectId(of: target) } ?? false
        return RailPinDrop.verdict(source: source, target: target, rows: rows, sameProject: same)
    }

    func setProjectOrder(_ order: [String]) {
        projectOrder = Array(order.prefix(RailProjectOrder.limit))
        defaults.set(projectOrder, forKey: RailProjectOrder.key)
        reflatten()
    }

    public var railHidden: Bool { mode == .icons }

    public func toggleRail() {
        if railHidden {
            let stored = defaults.object(forKey: Self.restoreKey) as? Double
            let w = stored.map { CGFloat($0) } ?? RailWidth.standard
            setWidth(max(w, RailWidth.fullFrom))
        } else {
            defaults.set(Double(width), forKey: Self.restoreKey)
            setWidth(RailWidth.minimum)
        }
    }

    public func moveSelection(_ step: RailSelect.Step, extend: Bool, fallback: SessionRef?) {
        selection.move(step, extend: extend, in: sessionOrder, from: fallback)
    }
}

extension RailModel {
    public func peekKeyboard(_ ref: SessionRef) {
        let i = rows.firstIndex { $0.isSession && $0.session == ref } ?? 0
        showPeek(ref, y: CGFloat(i) * Size.row + Size.row * 4)
    }
}
