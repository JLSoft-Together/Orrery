import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace

extension AppModel {
    public var restoreMode: RestoreMode {
        RestoreMode.read(settings.prefs.choice("restore"))
    }

    func offerRestore() async {
        guard let last = restore.previous else { return }
        let projects = last.restoreProjects
        let dirs = projects.compactMap(\.cwd).filter { !$0.isEmpty }
        let gone = await Task.detached(priority: .utility) { Self.missingDirs(dirs) }.value
        let decision = RestoreDecision.decide(run: restore.run, mode: restoreMode, hasLast: !projects.isEmpty, noPanes: workspace.layout.isEmpty && overlay == nil)
        switch decision {
        case .nothing:
            return
        case .auto:
            openLayout(last.filtered(.run(Set(projects.map(\.key))), gone: gone))
        case .picker(let unclean):
            showRestorePicker(RestorePickerModel(layout: last, gone: gone, unclean: unclean))
        }
    }

    nonisolated static func missingDirs(_ dirs: [String]) -> Set<String> {
        var out: Set<String> = []
        for d in Set(dirs) {
            var isDir: ObjCBool = false
            if !FileManager.default.fileExists(atPath: d, isDirectory: &isDir) || !isDir.boolValue { out.insert(d) }
        }
        return out
    }

    public func showRestorePicker(_ model: RestorePickerModel) {
        overlay = .restore(model)
    }

    public var restorePickerActions: RestorePickerActions {
        RestorePickerActions(
            restore: { [weak self] saved in self?.openLayout(saved) },
            dismiss: { [weak self] in self?.overlay = nil }
        )
    }
}
