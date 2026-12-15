import Foundation
import OrreryBridge
import FeatureWorkspace
import FeatureInbox

extension AppModel {
    func startCore() {
        guard coreTask == nil, let feed = monitor.derived else { return }
        coreTask = Task { [weak self] in
            for await next in feed.frames() {
                guard let self else { return }
                if self.core != next { self.core = next }
            }
        }
        pushCoreContexts()
    }

    func stopCore() {
        coreTask?.cancel()
        coreTask = nil
    }

    var corePaneFacts: CorePaneFacts {
        CorePaneFacts(
            paneKey: { [terminals] tab in terminals.paneId(tab.id) ?? tab.id },
            preset: { [weak self] tab in
                switch tab.source {
                case .shell: return "shell"
                case .changes: return "changes"
                case .files: return "files"
                case .session(let ref):
                    let p = self?.session(ref)?.provider ?? .claude
                    return p == .shell ? "shell" : p.rawValue
                }
            }
        )
    }

    public func pushCoreContexts() {
        guard let feed = monitor.derived else { return }
        let rail = CoreContexts.json(CoreContexts.rail(workspace.layout, facts: corePaneFacts))
        if rail != lastRailContext {
            lastRailContext = rail
            feed.setRailContext(rail)
        }
        let inbox = CoreContexts.json(CoreContexts.inbox(snoozed: Array(monitor.state.snoozes.keys)))
        if inbox != lastInboxContext {
            lastInboxContext = inbox
            feed.setInboxContext(inbox)
        }
        let usage = CoreContexts.json(CoreContexts.usage(self.usage.period))
        if usage != lastUsageQuery {
            lastUsageQuery = usage
            feed.setUsageQuery(usage)
        }
    }

    func refreshInbox() {
        let hints = Dictionary(core.inbox.compactMap { i in i.terminalId.map { ($0, i) } }, uniquingKeysWith: { a, _ in a })
        inbox.update(machineStates.map { m in
            InboxMachineInput(info: m.info, state: m.state, questions: hub.questions(machine: m.info.id), core: m.info.isLocal ? hints : [:])
        })
    }

    public func noticeTarget(for ref: SessionRef) -> CoreInboxItem? {
        guard ref.isLocal, let item = core.inboxItem(forTerminal: ref.id), item.paneKey != nil else { return nil }
        return item
    }
}
