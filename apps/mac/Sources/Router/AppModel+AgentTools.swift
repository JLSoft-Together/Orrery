import Foundation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureDisk
import FeatureRun
import FeatureAgentTools
import FeatureSettings

extension AppModel {
    static let secretMaxBytes = 512 * 1024

    func refreshTools(_ machines: [MachineState]) {
        if run.cwd != toolCwd, page == .run || run.cwd == nil { run.cwd = toolCwd }
        if page == .history { refreshHistory() }
        let tabs = workspace.layout.allTabs
        for tab in tabs {
            guard let ref = tab.session, let t = session(ref) else { continue }
            let previous = queueStatus[tab.id]
            queueStatus[tab.id] = t.status
            guard settings.queueAutoFill, t.provider != .unknown, let previous, previous != t.status else { continue }
            let id = tab.id
            _ = queues.sessionChanged(id, previous: previous, next: t.status) { [weak self] text in self?.pasteInto(tabId: id, text) }
        }
        let live = Set(tabs.map(\.id))
        for key in queueStatus.keys where !live.contains(key) { queueStatus[key] = nil }
    }

    func refreshHistory() {
        let state = monitor.state
        let sessions = state.orderedTerminals.map { t in
            HistorySession(id: t.id, title: t.displayName, project: Format.lastPathComponent(t.cwd ?? "") ?? "", status: t.status, startedAt: t.startedAt, endedAt: t.endedAt)
        }
        let spans = state.spans.byTerminal.values.flatMap { $0 }.map { HistorySpan(tool: $0.tool, start: $0.start, outcome: $0.outcome) }
        history.requestFeed = { [weak self] in
            for c in [ClientCommand.history, .heatmap, .timeline, .toolStats(days: 30, project: nil)] { self?.monitor.send(c) }
        }
        let hub = channels
        history.requestExt = { [weak self] in
            Task { [weak self] in
                guard case .success(let reply) = await hub.call("ccm:ext-status", [.null]), let data = try? JSONEncoder().encode(reply) else { return }
                self?.history.setExtStatus(String(decoding: data, as: UTF8.self))
            }
        }
        history.hasTerminals = !state.terminalOrder.isEmpty
        disk.tools.clean.openPaths = { [weak self] in self?.workspace.layout.allTabs.compactMap(\.cwd) ?? [] }
        workspace.sessionMeta = { [weak self] ref in self?.session(ref).map { (title: $0.displayName, cwd: ref.isLocal ? $0.cwd : nil) } }
        workspace.onDropRejected = { [weak self] in self?.rejectDrop() }
        history.promptSearch.send = { [weak self] in self?.monitor.send($0) }
        history.update(sessions: sessions, spans: spans, feed: state.history)
        history.askIfNeeded()
    }

    func pasteInto(tabId: String, _ text: String) {
        let input = paneInput
        Task { _ = await input.insert(text, into: .tab(tabId)) }
    }

    func pasteFocused(_ text: String) {
        guard let tab = workspace.focusedTab else { return }
        page = .workspace
        pasteInto(tabId: tab.id, text)
    }

    var promptVars: PromptVars {
        guard let tab = workspace.focusedTab else { return PromptVars() }
        let h = header(for: tab)
        return PromptVars(branch: h.branch, project: h.project, cwd: tab.cwd)
    }

    func promptItems() -> [PaletteItem] {
        let vars = promptVars
        return prompts.prompts(cwd: vars.cwd).map { p in
            PaletteItem(
                id: "prompt.\(p.id)", title: p.title, subtitle: String(p.body.prefix(80)), icon: .prompt, scope: "prompts",
                badge: PromptRules.looksSecret(p.body) ? L.s("tools.prompt.desktopOnly") : nil
            ) { [weak self] in
                self?.pasteFocused(PromptRules.expandVars(p.body, vars).text)
            }
        }
    }

    func guardCommit(repo: String, paths: [String]) async -> Bool {
        let limit = Self.secretMaxBytes
        let hits = await Task.detached(priority: .userInitiated) { () -> [SecretHit] in
            let files: [(path: String, text: String)] = paths.compactMap { rel in
                let url = URL(fileURLWithPath: repo).appendingPathComponent(rel)
                guard let data = try? Data(contentsOf: url), data.count <= limit, let text = String(data: data, encoding: .utf8) else { return nil }
                return (path: rel, text: text)
            }
            return SecretScan.scan(files)
        }.value
        guard !hits.isEmpty else { return true }
        return await withCheckedContinuation { cont in
            secretHits = hits
            secretRepo = repo
            secretProceed = { cont.resume(returning: true) }
            secretCancel = { cont.resume(returning: false) }
            overlay = .secretGuard
        }
    }

    func finishSecret(_ proceed: Bool) {
        let done = proceed ? secretProceed : secretCancel
        secretProceed = nil
        secretCancel = nil
        secretHits = []
        overlay = nil
        done?()
    }

    func unstageSecret(_ path: String) {
        guard let repo = secretRepo else { return }
        secretHits.removeAll { $0.path == path }
        let model = toolModels.changes.values.first { $0.repo == repo }
        Task { await model?.unstagePath(path) }
    }

    public func installFixtureChannels() {
        var replies: [String: JSONValue] = [:]
        for part in [RunFixtures.replies, DiskFixtures.replies, AgentToolsFixtures.replies, SettingsFixtures.replies] {
            replies.merge(part) { a, _ in a }
        }
        channels.channels = FakeChannels(replies)
    }
}
