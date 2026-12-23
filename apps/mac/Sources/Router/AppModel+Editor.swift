import Foundation
import Observation
import OrreryBridge
import FeatureFiles
import FeatureWorkspace

enum CloseAfter {
    case close([String])
    case restore(SavedLayout)
}

extension AppModel {
    public var editorDesk: EditorDesk {
        if let desk = toolModels.desk { return desk }
        let prefs = settings.prefs
        let desk = EditorDesk(hub: channels) { AutoSavePrefs(mode: prefs.choice("autoSave"), delayMs: prefs.count("autoSaveDelay")) }
        toolModels.desk = desk
        trackAutoSave(desk)
        return desk
    }

    private func trackAutoSave(_ desk: EditorDesk) {
        withObservationTracking {
            _ = desk.autoSave()
        } onChange: { [weak self, weak desk] in
            Task { @MainActor in
                guard let self, let desk else { return }
                desk.report()
                self.trackAutoSave(desk)
            }
        }
    }

    public func closeTab(_ id: String) {
        gate(.close([id]))
    }

    func openLayout(_ saved: SavedLayout) {
        overlay = nil
        gate(.restore(saved))
    }

    func gate(_ after: CloseAfter) {
        guard let (id, model) = blocker(after) else {
            apply(after)
            return
        }
        page = .workspace
        reveal(id)
        model.requestClose { [weak self] in self?.gate(after) }
    }

    private func blocker(_ after: CloseAfter) -> (String, FilesModel)? {
        let live = workspace.layout.allTabs.map(\.id)
        let doomed = switch after {
        case .close(let ids): ids.filter(live.contains)
        case .restore: live
        }
        for id in doomed {
            if let model = toolModels.files[id], model.isDirty { return (id, model) }
        }
        return nil
    }

    func reveal(_ id: String) {
        if let group = workspace.layout.groups.first(where: { $0.tabs.contains { $0.id == id } })?.id,
           let frame = workspace.layout.tree?.frames.first(where: { $0.folded && $0.keys.contains(group) }) {
            workspace.layout.toggleFold(frame.project)
        }
        workspace.activate(id)
    }

    private func apply(_ after: CloseAfter) {
        switch after {
        case .close(let ids):
            for id in ids { removeTab(id) }
        case .restore(let saved):
            page = .workspace
            let removed = workspace.layout.restore(saved) { [weak self] ref in self?.session(ref) != nil }
            for id in removed {
                terminals.close(id)
                toolModels.drop(id)
            }
            terminals.deferSpawn(TerminalWiring.deferredTabIds(groups: workspace.layout.groups))
            reopenSavedFiles()
        }
    }

    private func removeTab(_ id: String) {
        let title = workspace.layout.allTabs.first { $0.id == id }?.title
        workspace.layout.close(id)
        if let title { toastClosed(title) }
        terminals.close(id)
        toolModels.drop(id)
    }
}
