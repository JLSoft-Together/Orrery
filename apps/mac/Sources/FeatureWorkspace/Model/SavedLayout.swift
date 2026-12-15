import Foundation
import OrreryBridge

public enum SavedKind: String, Codable, Sendable {
    case session, shell, changes, files
}

public struct SavedTab: Codable, Sendable, Equatable {
    public var kind: SavedKind
    public var machine: String?
    public var sessionId: String?
    public var title: String
    public var cwd: String?
    public var mode: PaneMode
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
        }
        return SavedTab(kind: kind, machine: session?.machine, sessionId: sessionId, title: title, cwd: cwd, mode: mode)
    }
}

extension WorkspaceLayout {
    public func snapshot(name: String, now: Date = Date()) -> SavedLayout {
        let groups = self.groups.filter { !$0.tabs.isEmpty }.map { g in
            SavedGroup(
                weight: g.weight,
                activeIndex: g.tabs.firstIndex { $0.id == g.activeId } ?? 0,
                tabs: g.tabs.map(\.saved)
            )
        }
        return SavedLayout(name: name, savedAt: now, groups: groups)
    }

    @discardableResult
    public mutating func restore(_ saved: SavedLayout, sessionExists: (SessionRef) -> Bool) -> [String] {
        let removed = allTabs.map(\.id)
        var built: [PaneGroup] = []
        var seen: Set<SessionRef> = []
        for sg in saved.groups.prefix(Self.maxGroups) {
            var tabs: [PaneTab] = []
            var activeId: String?
            for (i, st) in sg.tabs.enumerated() {
                guard let tab = makeTab(st, exists: sessionExists, seen: &seen) else { continue }
                tabs.append(tab)
                if i == sg.activeIndex { activeId = tab.id }
            }
            guard !tabs.isEmpty else { continue }
            built.append(PaneGroup(id: nextId("g"), tabs: tabs, activeId: activeId ?? tabs[0].id, weight: max(sg.weight, 0)))
        }
        let total = built.reduce(0) { $0 + $1.weight }
        for i in built.indices {
            built[i].weight = total > 0 ? built[i].weight / total : 1.0 / Double(built.count)
        }
        groups = built
        focusedGroupId = built.first?.id
        return removed
    }

    private mutating func makeTab(_ st: SavedTab, exists: (SessionRef) -> Bool, seen: inout Set<SessionRef>) -> PaneTab? {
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
            return PaneTab(id: nextId("t"), source: .files, title: st.title, cwd: st.cwd)
        }
    }
}
