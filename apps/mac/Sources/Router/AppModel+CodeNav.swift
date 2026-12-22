import Foundation
import OrreryBridge
import OrreryUI
import FeatureFiles
import FeaturePalette

extension AppModel {
    func navigationItems() -> [PaletteItem] {
        let text = PaletteItem(id: "m8.compare.text", title: L.s("m8.cmd.compareText"), icon: .diff) { [weak self] in
            self?.overlay = .textCompare(TextCompareModel())
        }
        let tabs: [(NavTab, String, Icon)] = [(.search, "m8.cmd.findInFiles", .search), (.todo, "m8.cmd.todos", .tasks), (.outline, "m8.cmd.outline", .wrap)]
        return [text] + tabs.map { tab, key, icon in
            PaletteItem(id: "m8." + tab.rawValue, title: L.s(key), icon: icon) { [weak self] in self?.showFilesNav(tab) }
        }
    }

    func showFilesNav(_ tab: NavTab) {
        overlay = nil
        guard let root = toolCwd, !root.isEmpty else {
            showToast(ToastItem(.folder, title: L.s("m8.cmd.noFolder")))
            return
        }
        openTool(.files, cwd: root)
        guard let pane = workspace.layout.allTabs.first(where: { $0.source == .files && $0.cwd == root }) else { return }
        let model = filesModel(for: pane)
        Task {
            await model.start()
            await model.show(tab)
        }
    }
}
