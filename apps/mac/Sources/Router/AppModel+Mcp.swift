import Foundation
import Observation
import OrreryBridge
import FeatureWorkspace
import FeatureTerminal

@MainActor
@Observable
public final class McpWatch {
    public private(set) var missing: Set<String> = []
    public private(set) var generations: [String: Int] = [:]
    @ObservationIgnored var task: Task<Void, Never>?

    public init() {}

    public func generation(of tabId: String) -> Int { generations[tabId] ?? 0 }

    func apply(_ next: Set<String>) {
        if next != missing { missing = next }
    }

    func restarted(_ tabId: String) {
        generations[tabId, default: 0] += 1
        missing.remove(tabId)
    }
}

public enum McpWiring {
    public static let presets: Set<String> = ["claude", "codex"]
    public static let interval: Duration = .seconds(5)

    public static func reopen(tab: PaneTab, provider: Provider?) -> HubOpen? {
        guard let ref = tab.session, ref.isLocal, let provider, presets.contains(provider.rawValue) else { return nil }
        return .agentResume(preset: provider.rawValue, cwd: tab.cwd, model: nil, resume: ref.id)
    }
}

extension WorkspaceHooks {
    func with(reloadMcp: @escaping (PaneTab) -> Void) -> WorkspaceHooks {
        var h = self
        h.reloadMcp = reloadMcp
        return h
    }
}

extension AppModel {
    func startMcpWatch() {
        guard mcpWatch.task == nil else { return }
        mcpWatch.task = Task { [weak self] in
            while !Task.isCancelled {
                guard let self else { return }
                await self.refreshMcp()
                try? await Task.sleep(for: McpWiring.interval)
            }
        }
    }

    func stopMcpWatch() {
        mcpWatch.task?.cancel()
        mcpWatch.task = nil
    }

    func refreshMcp() async {
        guard let probe = paneWake else { return }
        let facts = corePaneFacts
        var items: [McpProbeItem] = []
        for tab in workspace.layout.allTabs where terminals.isLiveHub(tab.id) {
            let preset = facts.preset(tab)
            guard McpWiring.presets.contains(preset), let pty = terminals.paneId(tab.id) else { continue }
            items.append(McpProbeItem(tabId: tab.id, ptyId: pty, preset: preset))
        }
        mcpWatch.apply(await probe.mcpMissing(items))
    }

    public func reloadMcp(_ tab: PaneTab) {
        let provider = tab.session.flatMap { session($0)?.provider }
        guard let open = McpWiring.reopen(tab: tab, provider: provider), terminals.restart(tab.id, open: open) else { return }
        mcpWatch.restarted(tab.id)
        pushCoreContexts()
    }
}
