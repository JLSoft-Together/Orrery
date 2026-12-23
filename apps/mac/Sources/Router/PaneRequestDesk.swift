import Foundation
import OrreryBridge
import FeatureWorkspace

@MainActor
public final class PaneRequestDesk {
    public var take: (@MainActor () -> PaneRequestBatch?)?
    public let adopt = AdoptController()
    let files = AgentFileTabs()
    var seq: UInt64?
    var asks: [String] = []
    var watching = false

    init() {}
}

extension AppModel {
    func savedWorkspace(_ rail: CoreRailContext) -> CoreSavedWorkspace {
        var out = CoreContexts.savedWorkspace(rail)
        out.seq = paneRequests.seq ?? (paneRequests.take == nil ? nil : 0)
        let facts = corePaneFacts
        let tabs = Dictionary(workspace.layout.allTabs.map { (facts.paneKey($0), $0) }, uniquingKeysWith: { a, _ in a })
        for i in out.panes.indices {
            guard let tab = tabs[out.panes[i].key] else { continue }
            if tab.source == .shell, let agent = Self.agentPreset(tab.command) { out.panes[i].preset = agent }
            guard let pane = terminals.paneId(tab.id) else { continue }
            out.panes[i].origin = tab.coreKey ?? tab.id
            if terminals.isLiveHub(tab.id) { out.panes[i].sessionId = pane }
        }
        let names = Dictionary(workspace.layout.groups.compactMap { g in g.active.flatMap { $0.renamed ? (g.id, $0.title) : nil } }, uniquingKeysWith: { a, _ in a })
        for i in out.tabs.indices { out.tabs[i].name = names[out.tabs[i].key] }
        return out
    }

    static func agentPreset(_ command: String?) -> String? {
        guard let command, AgentCommand.isAgent(command) else { return nil }
        return command.split(separator: " ").first.map(String.init)
    }
}
