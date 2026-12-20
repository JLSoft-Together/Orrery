import Foundation
import Observation
import OrreryBridge
import OrreryUI
import FeatureWorkspace
import FeatureTerminal

@MainActor
@Observable
public final class McpWatch {
    public private(set) var missing: Set<String> = []
    public private(set) var generations: [String: Int] = [:]
    @ObservationIgnored var epoch = 0
    @ObservationIgnored var signature = ""
    @ObservationIgnored var lastRefresh: Date = .distantPast
    @ObservationIgnored var graces: [String: Task<Void, Never>] = [:]
    @ObservationIgnored var trailing: Task<Void, Never>?

    public init() {}

    public func generation(of tabId: String) -> Int { generations[tabId] ?? 0 }

    func begin() -> Int {
        epoch += 1
        return epoch
    }

    @discardableResult
    func commit(_ next: Set<String>, ticket: Int) -> Bool {
        guard ticket == epoch else { return false }
        apply(next)
        return true
    }

    func apply(_ next: Set<String>) {
        if next != missing { missing = next }
    }

    func restarted(_ tabId: String) {
        epoch += 1
        generations[tabId, default: 0] += 1
        graces[tabId]?.cancel()
        graces[tabId] = nil
        missing.remove(tabId)
    }

    func forget(_ tabId: String) {
        graces[tabId]?.cancel()
        graces[tabId] = nil
        generations[tabId] = nil
        if missing.contains(tabId) { missing.remove(tabId) }
    }

    func prune(alive: Set<String>) {
        for id in Set(generations.keys).union(graces.keys).union(missing) where !alive.contains(id) { forget(id) }
    }

    func cancelAll() {
        trailing?.cancel()
        trailing = nil
        for task in graces.values { task.cancel() }
        graces = [:]
    }
}

public enum McpWiring {
    public static let presets: Set<String> = ["claude", "codex"]
    public static let grace: Duration = .seconds(31)
    public static let minGap: TimeInterval = 2

    public static func resumeId(_ ref: SessionRef, provider: Provider) -> String? {
        let raw = provider == .codex && ref.id.hasPrefix("codex:") ? String(ref.id.dropFirst("codex:".count)) : ref.id
        return isUuid(raw) ? raw : nil
    }

    static func isUuid(_ v: String) -> Bool {
        let groups = v.split(separator: "-", omittingEmptySubsequences: false)
        return groups.count == 5 && zip(groups, [8, 4, 4, 4, 12]).allSatisfy { g, n in g.count == n && g.allSatisfy(\.isHexDigit) }
    }

    public static func reopen(tab: PaneTab, provider: Provider?) -> HubOpen? {
        guard let ref = tab.session, ref.isLocal, let provider, presets.contains(provider.rawValue), let id = resumeId(ref, provider: provider) else { return nil }
        return .agentResume(preset: provider.rawValue, cwd: tab.cwd, model: nil, resume: id)
    }
}

extension WorkspaceHooks {
    func with(reloadMcp: @escaping (PaneTab) -> Void, ownsPane: @escaping (PaneTab) -> Bool) -> WorkspaceHooks {
        var h = self
        h.reloadMcp = reloadMcp
        h.ownsPane = ownsPane
        return h
    }
}

extension AppModel {
    func stopMcpWatch() {
        mcpWatch.cancelAll()
    }

    func mcpPaneReady(_ tabId: String) {
        let tabs = workspace.layout.allTabs
        guard let tab = tabs.first(where: { $0.id == tabId }), McpWiring.presets.contains(corePaneFacts.preset(tab)) else { return }
        mcpWatch.graces[tabId]?.cancel()
        mcpWatch.graces[tabId] = Task { [weak self] in
            try? await Task.sleep(for: McpWiring.grace)
            guard !Task.isCancelled, let self, self.workspace.layout.allTabs.contains(where: { $0.id == tabId }) else { return }
            self.mcpWatch.graces[tabId] = nil
            await self.refreshMcp()
        }
    }

    func mcpAgentsChanged() {
        let facts = corePaneFacts
        let tabs = workspace.layout.allTabs
        mcpWatch.prune(alive: Set(tabs.map(\.id)))
        let signature = tabs.compactMap { tab -> String? in
            guard McpWiring.presets.contains(facts.preset(tab)), terminals.isLiveHub(tab.id) else { return nil }
            return "\(tab.id):\(status(for: tab)?.rawValue ?? "-")"
        }
        .sorted().joined(separator: ",")
        guard signature != mcpWatch.signature else { return }
        let hadAgents = !mcpWatch.signature.isEmpty
        mcpWatch.signature = signature
        if signature.isEmpty {
            if hadAgents { mcpWatch.commit([], ticket: mcpWatch.begin()) }
            return
        }
        requestMcpRefresh()
    }

    func requestMcpRefresh() {
        let wait = McpWiring.minGap - Date().timeIntervalSince(mcpWatch.lastRefresh)
        if wait <= 0 {
            mcpWatch.trailing?.cancel()
            mcpWatch.trailing = nil
            mcpWatch.lastRefresh = Date()
            Task { [weak self] in await self?.refreshMcp() }
            return
        }
        guard mcpWatch.trailing == nil else { return }
        mcpWatch.trailing = Task { [weak self] in
            try? await Task.sleep(for: .seconds(wait))
            guard !Task.isCancelled, let self else { return }
            self.mcpWatch.trailing = nil
            self.mcpWatch.lastRefresh = Date()
            await self.refreshMcp()
        }
    }

    func refreshMcp() async {
        guard let probe = paneWake else { return }
        let ticket = mcpWatch.begin()
        let facts = corePaneFacts
        var items: [McpProbeItem] = []
        for tab in workspace.layout.allTabs where terminals.isLiveHub(tab.id) {
            let preset = facts.preset(tab)
            guard McpWiring.presets.contains(preset), let pty = terminals.paneId(tab.id) else { continue }
            items.append(McpProbeItem(tabId: tab.id, ptyId: pty, preset: preset))
        }
        if !mcpWatch.commit(await probe.mcpMissing(items), ticket: ticket) { requestMcpRefresh() }
    }

    func mcpReopen(_ tab: PaneTab) -> HubOpen? {
        McpWiring.reopen(tab: tab, provider: tab.session.flatMap { session($0)?.provider })
    }

    func mcpReloadRefused(_ gate: McpReloadGate) {
        showToast(ToastItem(.info, title: L.s(gate.helpKey ?? "ws.mcp.reload.help.busy"), seconds: 4))
    }

    public func reloadMcp(_ tab: PaneTab) {
        let gate = McpReloadGate.gate(status: status(for: tab), owned: terminals.isSpawned(tab.id))
        guard gate == .ready else { return mcpReloadRefused(gate) }
        guard mcpReopen(tab) != nil else {
            showToast(ToastItem(.error, title: L.s("ws.mcp.reload.unavailable"), tone: .status(.error), seconds: 5))
            return
        }
        let id = tab.id
        presentConfirm(ConfirmRequest(
            icon: .refresh, title: L.s("ws.mcp.reload.confirm.title"), message: L.f("ws.mcp.reload.confirm.body", tab.title),
            confirmTitle: L.s("ws.mcp.reload.confirm.ok"), destructive: true
        ) { [weak self] in
            self?.overlay = nil
            self?.performReloadMcp(id)
        })
    }

    func performReloadMcp(_ tabId: String) {
        guard let tab = workspace.layout.allTabs.first(where: { $0.id == tabId }) else { return }
        let gate = McpReloadGate.gate(status: status(for: tab), owned: terminals.isSpawned(tabId))
        guard gate == .ready else { return mcpReloadRefused(gate) }
        guard let open = mcpReopen(tab), terminals.restart(tabId, open: open) else {
            showToast(ToastItem(.error, title: L.s("ws.mcp.reload.unavailable"), tone: .status(.error), seconds: 5))
            return
        }
        mcpWatch.restarted(tabId)
        pushCoreContexts()
    }
}
