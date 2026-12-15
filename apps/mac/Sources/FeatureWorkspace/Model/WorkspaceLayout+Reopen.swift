import Foundation
import OrreryBridge

public struct ClosedPane: Sendable, Equatable {
    public var tab: PaneTab
    public var groupId: String
    public var groupIndex: Int
    public var tabIndex: Int
}

extension WorkspaceLayout {
    public static let maxClosed = 10

    public var canReopen: Bool { !closed.isEmpty }

    mutating func recordClosed(_ tab: PaneTab, groupId: String, groupIndex: Int, tabIndex: Int) {
        closed.append(ClosedPane(tab: tab, groupId: groupId, groupIndex: groupIndex, tabIndex: tabIndex))
        if closed.count > Self.maxClosed { closed.removeFirst(closed.count - Self.maxClosed) }
    }

    @discardableResult
    public mutating func reopenClosed() -> PaneTab? {
        guard let entry = closed.popLast() else { return nil }
        if let ref = entry.tab.session, let existing = allTabs.first(where: { $0.session == ref }) {
            activate(existing.id)
            return existing
        }
        var tab = entry.tab
        tab.id = nextId("t")
        if tab.source == .shell { tab.command = nil }
        if let gi = index(ofGroup: entry.groupId) {
            let at = min(max(entry.tabIndex, 0), groups[gi].tabs.count)
            groups[gi].tabs.insert(tab, at: at)
            groups[gi].activeId = tab.id
            focusedGroupId = groups[gi].id
        } else if groups.count < Self.maxGroups, !(groups.count == 1 && groups[0].tabs.isEmpty) {
            let share = 1.0 / Double(groups.count + 1)
            for i in groups.indices { groups[i].weight *= (1 - share) }
            let g = PaneGroup(id: nextId("g"), tabs: [tab], activeId: tab.id, weight: share)
            groups.insert(g, at: min(max(entry.groupIndex, 0), groups.count))
            focusedGroupId = g.id
        } else {
            _ = add(tab)
        }
        return tab
    }
}
