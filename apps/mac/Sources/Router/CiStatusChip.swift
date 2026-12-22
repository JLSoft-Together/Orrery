import SwiftUI
import OrreryBridge
import OrreryUI
import FeatureGit

struct CiLook: Equatable {
    var tabId: String
    var state: CiState
    var branch: String
    var root: String?
}

extension AppModel {
    var ciLook: CiLook? {
        guard let cwd = focusedLocalCwd, !cwd.isEmpty else { return nil }
        for tab in workspace.layout.allTabs where tab.source == .log {
            guard let remote = toolModels.logs[tab.id]?.remote, let report = remote.ci.value, report.state != .none, let branch = remote.branch else { continue }
            if cwd == remote.root || cwd.hasPrefix(remote.root + "/") { return CiLook(tabId: tab.id, state: report.state, branch: branch) }
        }
        let feed = toolModels.ci
        guard let remote = feed.remote, feed.cwd == cwd, let report = remote.ci.value, report.state != .none, let branch = remote.branch else { return nil }
        return CiLook(tabId: "", state: report.state, branch: branch, root: remote.root)
    }

    func openCi(_ look: CiLook) {
        if let root = look.root {
            openTool(.log, cwd: root)
            guard let tab = workspace.layout.allTabs.first(where: { $0.source == .log && $0.cwd == root }), let remote = logModel(for: tab).remote else { return }
            Task { await remote.open(.pr) }
            return
        }
        guard let tab = workspace.layout.allTabs.first(where: { $0.id == look.tabId }), let remote = toolModels.logs[look.tabId]?.remote else { return }
        page = .workspace
        workspace.layout.activate(tab.id)
        Task { await remote.open(.pr) }
    }
}

struct CiStatusChip: View {
    let app: AppModel

    var body: some View {
        if let look = app.ciLook {
            Button { app.openCi(look) } label: {
                Chip(L.f("m12.ci.chip", L.s(look.state.key)), icon: Icon.status(look.state.status), tone: .status(look.state.status), id: "status.ci")
            }
            .buttonStyle(.plain)
            .help(L.f("m12.ci.tip", look.branch))
            .accessibilityLabel(L.f("m12.ci.chip", L.s(look.state.key)) + ", " + look.branch)
        }
    }
}
