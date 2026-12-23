import Foundation

extension WorkspaceLayout {
    @discardableResult
    public mutating func openBackground(_ source: PaneSource, title: String, cwd: String?, command: String? = nil, coreKey: String? = nil, group: String? = nil) -> String {
        var tab = PaneTab(id: nextId("t"), source: source, title: title, cwd: cwd, command: command)
        tab.coreKey = coreKey
        let gi = index(ofGroup: group) ?? ensureGroup()
        groups[gi].tabs.append(tab)
        if groups[gi].activeId == nil { groups[gi].activeId = tab.id }
        return tab.id
    }

    public mutating func setCoreKey(_ tabId: String, _ key: String) {
        for gi in groups.indices {
            if let ti = groups[gi].tabs.firstIndex(where: { $0.id == tabId }) { groups[gi].tabs[ti].coreKey = key }
        }
    }

    public mutating func claimCoreKey(_ tabId: String, _ key: String) {
        for gi in groups.indices {
            for ti in groups[gi].tabs.indices {
                if groups[gi].tabs[ti].id == tabId {
                    groups[gi].tabs[ti].coreKey = key
                } else if groups[gi].tabs[ti].coreKey == key {
                    groups[gi].tabs[ti].coreKey = nil
                }
            }
        }
    }

    public mutating func setFile(_ tabId: String, _ path: String?) {
        for gi in groups.indices {
            if let ti = groups[gi].tabs.firstIndex(where: { $0.id == tabId && $0.file != path }) { groups[gi].tabs[ti].file = path }
        }
    }

    public mutating func setTitle(_ tabId: String, _ title: String) {
        for gi in groups.indices {
            if let ti = groups[gi].tabs.firstIndex(where: { $0.id == tabId && !$0.renamed }) { groups[gi].tabs[ti].title = title }
        }
    }

    @discardableResult
    public mutating func moveBackground(_ tabId: String, to groupId: String) -> Bool {
        guard let from = groups.firstIndex(where: { $0.tabs.contains { $0.id == tabId } }), groups[from].id != groupId, let to = index(ofGroup: groupId) else { return false }
        let ti = groups[from].tabs.firstIndex { $0.id == tabId }!
        let tab = groups[from].tabs.remove(at: ti)
        groups[to].tabs.append(tab)
        if groups[to].activeId == nil { groups[to].activeId = tab.id }
        let rest = groups[from].tabs
        if groups[from].activeId == tabId { groups[from].activeId = rest.isEmpty ? nil : rest[min(ti, rest.count - 1)].id }
        if rest.isEmpty {
            let removed = groups.remove(at: from)
            tree = tree?.removing(removed.id)
            if focusedGroupId == removed.id { focusedGroupId = groupId }
        }
        settleFrames()
        return true
    }
}
