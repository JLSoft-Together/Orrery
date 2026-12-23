import Foundation
import OrreryBridge
import OrreryUI
import FeatureFiles
import FeatureRun
import FeatureWorkspace

@MainActor
final class AgentFileTabs {
    static let max = 8
    private(set) var aimed: [String: (turn: Int, path: String)] = [:]
    private(set) var opened: [String] = []
    private var turn = 0

    func aim(_ tab: String, at path: String) -> Int {
        turn += 1
        aimed[tab] = (turn, path)
        return turn
    }

    func landed(_ tab: String, _ turn: Int) {
        if aimed[tab]?.turn == turn { aimed[tab] = nil }
    }

    func isLatest(_ tab: String, _ turn: Int) -> Bool { aimed[tab]?.turn == turn }

    func remember(_ tab: String) {
        opened.removeAll { $0 == tab }
        opened.append(tab)
    }

    func keep(_ live: Set<String>) {
        opened.removeAll { !live.contains($0) }
        aimed = aimed.filter { live.contains($0.key) }
    }
}

extension AppModel {
    func openAgentFile(key: String, root: String, path: String, line: Int?, group: String?) -> String {
        let files = paneRequests.files
        let tabs = workspace.layout.allTabs
        files.keep(Set(tabs.map(\.id)))
        let same = tabs.filter { $0.source == .files && $0.cwd == root }
        let name = L.f("files.tab", Format.lastPathComponent(path) ?? path)
        let id: String
        if let old = same.first(where: { shownFile($0) == path }) ?? same.first(where: { shownFile($0) == nil }) {
            id = old.id
        } else if same.count >= AgentFileTabs.max, let old = replaceable(same).first(where: { canReplace($0) }) {
            id = old
            workspace.layout.setTitle(id, name)
            files.remember(id)
        } else {
            id = workspace.layout.openBackground(.files, title: name, cwd: root, group: group)
            files.remember(id)
        }
        workspace.layout.claimCoreKey(id, key)
        if let tab = workspace.layout.allTabs.first(where: { $0.id == id }) { aim(tab, at: path, line: line) }
        return id
    }

    func showAgentFile(_ tab: PaneTab, key: String, path: String, line: Int?) -> String {
        let (root, full) = agentFilePlace(path, cwd: tab.cwd)
        let shown = shownFile(tab)
        if root == tab.cwd, shown == nil || shown == full {
            aim(tab, at: full, line: line)
            return tab.id
        }
        let group = workspace.layout.groups.first { $0.tabs.contains { $0.id == tab.id } }?.id
        return openAgentFile(key: key, root: root, path: full, line: line, group: group)
    }

    func agentFilePlace(_ path: String, cwd: String?) -> (root: String, path: String) {
        let inside = cwd.flatMap { root in ProjectPath.inside(path, root: root).map { (root, $0) } }
        return inside ?? ((path as NSString).deletingLastPathComponent, path)
    }

    func reopenSavedFiles() {
        for tab in workspace.layout.allTabs where tab.source == .files && filesModel(tabId: tab.id) == nil {
            guard let path = tab.file else { continue }
            let model = filesModel(for: tab)
            Task {
                await model.start()
                if model.openPath == nil, paneRequests.files.aimed[tab.id] == nil { await model.open(path) }
            }
        }
    }

    func followFile(_ tabId: String, _ path: String?) {
        guard workspace.layout.allTabs.contains(where: { $0.id == tabId && $0.file != nil }) else { return }
        workspace.layout.setFile(tabId, path)
    }

    private func replaceable(_ same: [PaneTab]) -> [String] {
        let opened = paneRequests.files.opened
        let restored = same.filter { $0.file != nil && !opened.contains($0.id) }.map(\.id)
        return restored + opened.filter { id in same.contains { $0.id == id } }
    }

    private func shownFile(_ tab: PaneTab) -> String? {
        paneRequests.files.aimed[tab.id]?.path ?? filesModel(tabId: tab.id)?.openPath ?? tab.file
    }

    private func canReplace(_ id: String) -> Bool {
        filesModel(tabId: id)?.edit == nil && !workspace.layout.groups.contains { $0.active?.id == id }
    }

    private func aim(_ tab: PaneTab, at path: String, line: Int?) {
        let model = filesModel(for: tab)
        let files = paneRequests.files
        let turn = files.aim(tab.id, at: path)
        workspace.layout.setFile(tab.id, path)
        let before = model.openPath
        Task {
            await model.start()
            guard files.isLatest(tab.id, turn) else { return }
            if model.openPath == before || model.openPath == path { await model.open(path) }
            files.landed(tab.id, turn)
            if let line { model.reveal(path: path, line: line) }
        }
    }
}
