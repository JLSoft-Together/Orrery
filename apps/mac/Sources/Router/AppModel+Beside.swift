import AppKit
import OrreryBridge
import FeatureWorkspace

extension AppModel {
    public func openBeside(_ ref: SessionRef) {
        openSession(ref)
        guard let tab = workspace.layout.allTabs.first(where: { $0.session == ref }), workspace.paneLayoutContext(for: tab).canDetach else { return }
        workspace.runPaneLayout(.detach, tab: tab)
    }

    func revealFolder(_ path: String) {
        NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)])
    }

}
