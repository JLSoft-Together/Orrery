import Foundation
import OrreryBridge
import OrreryUI

public enum TabName {
    public static let maxLength = 60

    public static func clean(_ raw: String) -> String? {
        let collapsed = raw.split(whereSeparator: \.isWhitespace).joined(separator: " ")
        guard !collapsed.isEmpty else { return nil }
        return String(collapsed.prefix(maxLength))
    }

    public static func automatic(_ tab: PaneTab) -> String? {
        let folder = tab.cwd.flatMap { Format.lastPathComponent($0) ?? $0 }
        switch tab.source {
        case .session: return nil
        case .shell: return tab.command == nil ? L.s("ws.shellTitle") : nil
        case .changes: return folder.map { L.f("changes.tab", $0) }
        case .files: return folder.map { L.f("files.tab", $0) }
        case .log: return folder.map { L.f("log.tab", $0) }
        }
    }
}

extension WorkspaceLayout {
    @discardableResult
    public mutating func renameTab(_ tabId: String, to raw: String) -> Bool {
        guard let name = TabName.clean(raw) else { return false }
        for gi in groups.indices {
            if let ti = groups[gi].tabs.firstIndex(where: { $0.id == tabId }) {
                if !groups[gi].tabs[ti].renamed { groups[gi].tabs[ti].autoTitle = groups[gi].tabs[ti].title }
                groups[gi].tabs[ti].title = name
                groups[gi].tabs[ti].renamed = true
                return true
            }
        }
        return false
    }

    @discardableResult
    public mutating func resetTabName(_ tabId: String) -> Bool {
        for gi in groups.indices {
            if let ti = groups[gi].tabs.firstIndex(where: { $0.id == tabId }), groups[gi].tabs[ti].renamed {
                if let auto = groups[gi].tabs[ti].autoTitle ?? TabName.automatic(groups[gi].tabs[ti]) { groups[gi].tabs[ti].title = auto }
                groups[gi].tabs[ti].renamed = false
                groups[gi].tabs[ti].autoTitle = nil
                return true
            }
        }
        return false
    }

    public func siblingIds(of tabId: String) -> [String] {
        guard let g = groups.first(where: { $0.tabs.contains { $0.id == tabId } }) else { return [] }
        return g.tabs.map(\.id).filter { $0 != tabId }
    }

    public func group(of tabId: String) -> PaneGroup? {
        groups.first { $0.tabs.contains { $0.id == tabId } }
    }
}
