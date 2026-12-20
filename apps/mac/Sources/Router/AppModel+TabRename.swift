import Foundation
import FeatureWorkspace

extension AppModel {
    public func renameFocusedTab() -> Bool {
        guard page == .workspace, overlay == nil, let tab = workspace.focusedTab else { return false }
        workspace.activate(tab.id)
        workspace.renamingTabId = tab.id
        return true
    }
}
