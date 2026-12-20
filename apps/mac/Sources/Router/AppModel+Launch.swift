import AppKit
import Foundation
import OrreryBridge
import OrreryUI
import FeatureLaunch
import FeatureWorkspace

extension AppModel {
    func makeNewSession(preferring cwd: String?) -> NewSessionModel {
        NewSessionModel(
            machines: launchMachines(), preferredProject: cwd, defaults: defaults, git: git,
            claudeLimits: monitor.state.limits, codexLimits: monitor.state.codexLimits
        )
    }
}

extension AppModel {
    func browseProjectItem() -> PaletteItem {
        PaletteItem(id: "p.browse", title: L.s("projects.browse"), subtitle: L.s("projects.browse.hint"), icon: .folder, scope: "projects") { [weak self] in
            self?.browseProject()
        }
    }

    func browseProject() {
        overlay = nil
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true
        panel.canChooseFiles = false
        panel.allowsMultipleSelection = false
        panel.prompt = L.s("projects.browse.open")
        panel.begin { [weak self] result in
            guard result == .OK, let url = panel.url else { return }
            let path = url.path
            Task { @MainActor in
                self?.openProjectTab(ProjectEntry(key: "dir|\(path)", name: Format.lastPathComponent(path) ?? path, root: path))
            }
        }
    }
}
