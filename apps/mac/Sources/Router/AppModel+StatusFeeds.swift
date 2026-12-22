import Foundation
import Observation
import OrreryBridge
import FeatureWorkspace
import FeatureGit
import FeatureNotify

@MainActor
@Observable
final class CiFeed {
    var remote: RemoteModel?
    var cwd = ""
    @ObservationIgnored var key = ""
    @ObservationIgnored var checkedAt: Date?
    @ObservationIgnored var resolve: @Sendable (String) -> (root: String, branch: String?)? = { CiFeed.head($0) }

    nonisolated static func head(_ cwd: String) -> (root: String, branch: String?)? {
        guard let loc = RepoLocation.resolve(cwd) else { return nil }
        let text = (try? String(contentsOfFile: loc.gitDir + "/HEAD", encoding: .utf8))?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        let prefix = "ref: refs/heads/"
        return (loc.top, text.hasPrefix(prefix) ? String(text.dropFirst(prefix.count)) : nil)
    }
}

@MainActor
@Observable
final class ShellLimits {
    var byTab: [String: String] = [:]
    @ObservationIgnored var reading = false
}

extension AppModel {
    var focusedBranch: String {
        workspace.focusedSession.flatMap { session($0)?.gitBranch } ?? ""
    }

    func followCi(now: Date = Date()) async {
        let feed = toolModels.ci
        guard let cwd = focusedLocalCwd, !cwd.isEmpty, !logCovers(cwd) else { return }
        let key = cwd + "\n" + focusedBranch
        if key == feed.key, let at = feed.checkedAt, now.timeIntervalSince(at) < RemoteModel.refreshInterval { return }
        feed.key = key
        feed.checkedAt = now
        let resolve = feed.resolve
        let found = await Task.detached(priority: .utility) { resolve(cwd) }.value
        guard feed.key == key else { return }
        if feed.remote == nil {
            guard found != nil else { return }
            let remote = RemoteModel(channels: HubChannels(channels))
            remote.mask = { NotificationText.mask($0) }
            channels.listen { [weak remote] event in remote?.receive(event) }
            feed.remote = remote
        }
        feed.cwd = cwd
        feed.remote?.setRepo(root: found?.root, branch: found?.branch)
        feed.remote?.refreshIfDue()
    }

    private func logCovers(_ cwd: String) -> Bool {
        toolModels.logs.values.contains { model in
            guard let root = model.remote?.root, !root.isEmpty else { return false }
            return cwd == root || cwd.hasPrefix(root + "/")
        }
    }

    func followShellLimits(now: Date = Date()) async {
        let limits = toolModels.limits
        guard !limits.reading else { return }
        limits.reading = true
        defer { limits.reading = false }
        let hit = monitor.state.orderedTerminals.compactMap { t -> (pid: Int, resetsAt: String)? in
            guard t.endedAt == nil, let pid = t.processId, let at = t.limitHit?.resetsAt, LimitReset.date(at, now: now) != nil else { return nil }
            return (pid, at)
        }
        var next: [String: String] = [:]
        if !hit.isEmpty, let hub = terminals.hub {
            var panes: [String: String] = [:]
            for tab in workspace.layout.allTabs where tab.source == .shell && terminals.isLiveHub(tab.id) {
                if let pane = terminals.paneId(tab.id) { panes[pane] = tab.id }
            }
            for item in hit where !panes.isEmpty {
                if let owner = await hub.ownerOf(item.pid), let tab = panes[owner] { next[tab] = item.resetsAt }
            }
        }
        guard limits.byTab != next else { return }
        limits.byTab = next
    }

    func followStatus() {
        Task {
            await followShellLimits()
            await followCi()
        }
    }
}
