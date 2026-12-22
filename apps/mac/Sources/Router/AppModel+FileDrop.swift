import OrreryUI

extension AppModel {
    @discardableResult
    public func pasteDroppedFiles(_ text: String) -> Bool {
        guard !text.isEmpty, overlay == nil, !settingsOpen else { return false }
        if page == .workspace, let tab = workspace.layout.focusedTab, TerminalWiring.isTerminal(tab), tabPaste()(text + " ", tab.id) { return true }
        showToast(ToastItem(.info, title: L.s("drop.noTerminal"), tone: .status(.waiting), seconds: 4))
        return false
    }
}
