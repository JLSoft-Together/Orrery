import Foundation
import AppKit
import OrreryBridge
import OrreryUI
import FeatureWorkspace

extension AppModel {
    public func toggleCommandPanel() {
        if page != .orbit {
            page = .orbit
            orbit.commandsOpen = true
        } else {
            orbit.commandsOpen.toggle()
        }
    }

    var workspaceFocusMode: Bool { workspace.isFocusMode }

    public func toggleFocusMode() {
        page = .workspace
        workspace.toggleFocus()
    }

    public func reopenClosed() {
        guard workspace.layout.canReopen else { return }
        page = .workspace
        workspace.layout.reopenClosed()
    }

    public func showLayouts() {
        overlay = .layouts
    }

    public var layoutsActions: LayoutsActions {
        LayoutsActions(
            save: { [weak self] name in
                guard let self else { return }
                self.layouts.save(self.workspace.layout.snapshot(name: name))
            },
            open: { [weak self] saved in self?.openLayout(saved) },
            delete: { [weak self] name in self?.layouts.delete(name) },
            dismiss: { [weak self] in self?.overlay = nil }
        )
    }

    func openLayout(_ saved: SavedLayout) {
        overlay = nil
        page = .workspace
        let removed = workspace.layout.restore(saved) { [weak self] ref in self?.session(ref) != nil }
        for id in removed {
            terminals.close(id)
            toolModels.drop(id)
        }
        terminals.deferSpawn(TerminalWiring.deferredTabIds(groups: workspace.layout.groups))
    }

    public func showOverview() {
        if case .overview = overlay {
            overview?.next()
            return
        }
        let tabs = workspace.layout.allTabs
        guard !tabs.isEmpty else { return }
        page = .workspace
        let terms = terminals
        let source = OverviewSource(
            title: { $0.title },
            status: { [weak self] in self?.status(for: $0) },
            subtitle: { [weak self] tab in
                guard let self else { return tab.cwd }
                let h = self.header(for: tab)
                return [h.project, h.branch].compactMap { $0 }.joined(separator: " / ")
            },
            tail: { terms.tail($0) }
        )
        overview = PaneOverview(items: PaneOverview.items(tabs: tabs, mru: workspace.mru, source: source), startAt: 1)
        overviewByKey = NSEvent.modifierFlags.contains(.control)
        overlay = .overview
    }

    public func commitOverview(_ id: String? = nil) {
        guard case .overview = overlay else { return }
        let target = id ?? overview?.selectedId
        overlay = nil
        overview = nil
        if let target { workspace.activate(target) }
    }

    public func previousOverview() {
        if case .overview = overlay { overview?.previous() } else { showOverview() }
    }

    public func dismissOverview() {
        overlay = nil
        overview = nil
    }

    public func controlReleased() {
        guard case .overview = overlay, overviewByKey else { return }
        commitOverview()
    }
}
