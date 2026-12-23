import Foundation
import OrreryBridge

public enum SavedKind: String, Codable, Sendable {
    case session, shell, changes, files, log
}

public struct SavedTab: Codable, Sendable, Equatable {
    public var kind: SavedKind
    public var machine: String?
    public var sessionId: String?
    public var title: String
    public var cwd: String?
    public var mode: PaneMode
    public var renamed: Bool? = nil
    public var autoTitle: String? = nil
    public var file: String? = nil
}

public struct SavedGroup: Codable, Sendable, Equatable {
    public var weight: Double
    public var activeIndex: Int
    public var tabs: [SavedTab]
}

public struct SavedLayout: Codable, Sendable, Equatable {
    public var name: String
    public var savedAt: Date
    public var groups: [SavedGroup]
    public var tree: String? = nil

    public var paneCount: Int { groups.reduce(0) { $0 + $1.tabs.count } }
}

extension PaneTab {
    var saved: SavedTab {
        let kind: SavedKind
        switch source {
        case .session: kind = .session
        case .shell: kind = .shell
        case .changes: kind = .changes
        case .files: kind = .files
        case .log: kind = .log
        }
        return SavedTab(kind: kind, machine: session?.machine, sessionId: sessionId, title: title, cwd: cwd, mode: mode, renamed: renamed ? true : nil, autoTitle: renamed ? autoTitle : nil, file: source == .files ? file : nil)
    }
}

extension WorkspaceLayout {
    public func snapshot(name: String, now: Date = Date()) -> SavedLayout {
        let live = self.groups.filter { !$0.tabs.isEmpty }
        var ids: [String: String] = [:]
        for (i, g) in live.enumerated() { ids[g.id] = String(i) }
        var json: String?
        if var t = tree {
            for g in self.groups where g.tabs.isEmpty { t = t.removing(g.id) ?? t }
            json = t.renaming(ids).json
        }
        let groups = live.map { g in
            SavedGroup(
                weight: tree?.box(g.id)?.w ?? 1.0 / Double(max(live.count, 1)),
                activeIndex: g.tabs.firstIndex { $0.id == g.activeId } ?? 0,
                tabs: g.tabs.map(\.saved)
            )
        }
        return SavedLayout(name: name, savedAt: now, groups: groups, tree: json)
    }

    @discardableResult
    public mutating func restore(_ saved: SavedLayout, sessionExists: (SessionRef) -> Bool) -> [String] {
        let removed = allTabs.map(\.id)
        var built: [PaneGroup] = []
        var weights: [Double] = []
        var idMap: [String: String] = [:]
        var dropped: [String] = []
        var seen: Set<SessionRef> = []
        for (index, sg) in saved.groups.prefix(Self.maxGroups).enumerated() {
            var tabs: [PaneTab] = []
            var activeId: String?
            for (i, st) in sg.tabs.enumerated() {
                guard let tab = makeTab(st, exists: sessionExists, seen: &seen) else { continue }
                tabs.append(tab)
                if i == sg.activeIndex { activeId = tab.id }
            }
            guard !tabs.isEmpty else {
                dropped.append(String(index))
                continue
            }
            let g = PaneGroup(id: nextId("g"), tabs: tabs, activeId: activeId ?? tabs[0].id)
            idMap[String(index)] = g.id
            weights.append(max(sg.weight, 0.0001))
            built.append(g)
        }
        var restored: WsTree?
        if let json = saved.tree {
            var cand = WsTree(json: json)
            if cand.isValid {
                for d in dropped { cand = cand.removing(d) ?? cand }
                if Set(cand.leaves) == Set(idMap.keys) { restored = cand.renaming(idMap) }
            }
        }
        tree = restored ?? rowTree(ids: built.map(\.id), weights: weights)
        groups = built
        settleFrames()
        focusedGroupId = built.first?.id
        return removed
    }

    private mutating func makeTab(_ st: SavedTab, exists: (SessionRef) -> Bool, seen: inout Set<SessionRef>) -> PaneTab? {
        guard var tab = makeBareTab(st, exists: exists, seen: &seen) else { return nil }
        if st.renamed == true {
            tab.renamed = true
            tab.autoTitle = st.autoTitle
        }
        return tab
    }

    private mutating func makeBareTab(_ st: SavedTab, exists: (SessionRef) -> Bool, seen: inout Set<SessionRef>) -> PaneTab? {
        switch st.kind {
        case .session:
            guard let sid = st.sessionId else { return nil }
            let ref = st.machine.map { SessionRef(machine: $0, id: sid) } ?? SessionRef(id: sid)
            guard exists(ref), seen.insert(ref).inserted else { return nil }
            return PaneTab(id: nextId("t"), source: .session(ref), title: st.title, cwd: st.cwd, mode: st.mode)
        case .shell:
            return PaneTab(id: nextId("t"), source: .shell, title: st.title, cwd: st.cwd)
        case .changes:
            return PaneTab(id: nextId("t"), source: .changes, title: st.title, cwd: st.cwd)
        case .files:
            var tab = PaneTab(id: nextId("t"), source: .files, title: st.title, cwd: st.cwd)
            tab.file = st.file
            return tab
        case .log:
            return PaneTab(id: nextId("t"), source: .log, title: st.title, cwd: st.cwd)
        }
    }
}
