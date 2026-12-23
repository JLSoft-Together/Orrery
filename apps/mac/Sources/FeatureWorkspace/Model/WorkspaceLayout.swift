import Foundation
import OrreryBridge

public enum PaneSource: Sendable, Equatable, Hashable {
    case session(SessionRef)
    case shell
    case changes
    case files
    case log
}

public enum PaneMode: String, Sendable, Equatable, Codable {
    case terminal, chat

    public var toggled: PaneMode { self == .terminal ? .chat : .terminal }
}

public struct PaneTab: Sendable, Equatable, Identifiable {
    public var id: String
    public var source: PaneSource
    public var title: String
    public var cwd: String?
    public var mode: PaneMode
    public var command: String?
    public var renamed = false
    public var autoTitle: String?
    public var coreKey: String?
    public var file: String?

    public init(id: String, source: PaneSource, title: String, cwd: String?, mode: PaneMode = .terminal, command: String? = nil) {
        self.command = command
        self.id = id
        self.source = source
        self.title = title
        self.cwd = cwd
        self.mode = mode
    }

    public var session: SessionRef? {
        if case .session(let ref) = source { return ref }
        return nil
    }

    public var sessionId: String? { session?.id }
}

public struct PaneGroup: Sendable, Equatable, Identifiable {
    public var id: String
    public var tabs: [PaneTab]
    public var activeId: String?

    public var active: PaneTab? { tabs.first { $0.id == activeId } ?? tabs.first }
}

public struct WorkspaceLayout: Sendable, Equatable {
    public static let hardMax = 16
    public static let defaultMax = 12

    public var maxGroups = Self.defaultMax

    public internal(set) var groups: [PaneGroup] = []
    public internal(set) var tree: WsTree?
    public internal(set) var focusedGroupId: String?
    public internal(set) var closed: [ClosedPane] = []
    var counter = 0

    public init() {}

    public var focusedGroup: PaneGroup? { groups.first { $0.id == focusedGroupId } ?? groups.first }
    public var focusedTab: PaneTab? { focusedGroup?.active }
    public var isEmpty: Bool { groups.allSatisfy { $0.tabs.isEmpty } }

    mutating func nextId(_ prefix: String) -> String {
        counter += 1
        return "\(prefix)\(counter)"
    }

    func index(ofGroup id: String?) -> Int? {
        groups.firstIndex { $0.id == id }
    }

    mutating func ensureGroup() -> Int {
        if let i = index(ofGroup: focusedGroupId) { return i }
        if !groups.isEmpty {
            focusedGroupId = groups[0].id
            return 0
        }
        let g = PaneGroup(id: nextId("g"), tabs: [], activeId: nil)
        attach(g, after: nil)
        focusedGroupId = g.id
        return 0
    }

    @discardableResult
    public mutating func openSession(_ sessionId: String, title: String, cwd: String?) -> String {
        openSession(SessionRef(id: sessionId), title: title, cwd: cwd)
    }

    @discardableResult
    public mutating func openSession(_ ref: SessionRef, title: String, cwd: String?) -> String {
        for (gi, g) in groups.enumerated() {
            if let tab = g.tabs.first(where: { $0.session == ref }) {
                groups[gi].activeId = tab.id
                focusedGroupId = g.id
                return tab.id
            }
        }
        return add(PaneTab(id: nextId("t"), source: .session(ref), title: title, cwd: cwd))
    }

    @discardableResult
    public mutating func openTool(_ source: PaneSource, title: String, cwd: String) -> String {
        for (gi, g) in groups.enumerated() {
            if let tab = g.tabs.first(where: { $0.source == source && $0.cwd == cwd }) {
                groups[gi].activeId = tab.id
                focusedGroupId = g.id
                return tab.id
            }
        }
        return add(PaneTab(id: nextId("t"), source: source, title: title, cwd: cwd))
    }

    @discardableResult
    public mutating func openShell(title: String, cwd: String?, command: String? = nil) -> String {
        add(PaneTab(id: nextId("t"), source: .shell, title: title, cwd: cwd, command: command))
    }

    mutating func add(_ tab: PaneTab) -> String {
        let gi = ensureGroup()
        groups[gi].tabs.append(tab)
        groups[gi].activeId = tab.id
        return tab.id
    }

    public mutating func activate(_ tabId: String) {
        for (gi, g) in groups.enumerated() where g.tabs.contains(where: { $0.id == tabId }) {
            groups[gi].activeId = tabId
            focusedGroupId = g.id
        }
    }

    public mutating func focus(group id: String) {
        if index(ofGroup: id) != nil { focusedGroupId = id }
    }

    public mutating func close(_ tabId: String) {
        guard let gi = groups.firstIndex(where: { $0.tabs.contains { $0.id == tabId } }) else { return }
        let ti = groups[gi].tabs.firstIndex { $0.id == tabId }!
        recordClosed(groups[gi].tabs[ti], groupId: groups[gi].id, groupIndex: gi, tabIndex: ti)
        groups[gi].tabs.remove(at: ti)
        if groups[gi].activeId == tabId {
            let tabs = groups[gi].tabs
            groups[gi].activeId = tabs.isEmpty ? nil : tabs[min(ti, tabs.count - 1)].id
        }
        if groups[gi].tabs.isEmpty && groups.count > 1 {
            let removed = groups.remove(at: gi)
            tree = tree?.removing(removed.id)
            if focusedGroupId == removed.id { focusedGroupId = groups[max(0, gi - 1)].id }
            settleFrames()
        }
    }

    @discardableResult
    public mutating func splitRight(title: String, cwd: String?, row: Bool = true) -> String? {
        guard groups.count < maxGroups else { return nil }
        let gi = ensureGroup()
        let tab = PaneTab(id: nextId("t"), source: .shell, title: title, cwd: cwd)
        let g = PaneGroup(id: nextId("g"), tabs: [tab], activeId: tab.id)
        attach(g, after: groups[gi].id, row: row)
        focusedGroupId = g.id
        settleFrames()
        return tab.id
    }

    public mutating func toggleMode(_ tabId: String? = nil) {
        guard let id = tabId ?? focusedTab?.id else { return }
        for gi in groups.indices {
            if let ti = groups[gi].tabs.firstIndex(where: { $0.id == id }), groups[gi].tabs[ti].sessionId != nil {
                groups[gi].tabs[ti].mode = groups[gi].tabs[ti].mode.toggled
            }
        }
    }

    public mutating func setMode(_ tabId: String, _ mode: PaneMode) {
        for gi in groups.indices {
            if let ti = groups[gi].tabs.firstIndex(where: { $0.id == tabId }), groups[gi].tabs[ti].sessionId != nil {
                groups[gi].tabs[ti].mode = mode
            }
        }
    }

    public mutating func retitle(session ref: SessionRef, title: String) {
        for gi in groups.indices {
            for ti in groups[gi].tabs.indices where groups[gi].tabs[ti].session == ref {
                if groups[gi].tabs[ti].renamed {
                    groups[gi].tabs[ti].autoTitle = title
                } else if groups[gi].tabs[ti].title != title {
                    groups[gi].tabs[ti].title = title
                }
            }
        }
    }

    public var allTabs: [PaneTab] { groups.flatMap(\.tabs) }
}
