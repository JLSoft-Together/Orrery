import Foundation
import OrreryBridge
import FeatureWorkspace
import FeatureInbox
import FeatureRail

extension AppModel {
    func startCore() {
        guard coreTask == nil, let feed = monitor.derived else { return }
        workspaceMirror.write = { [weak self] json in await self?.paneWake?.save(panesJson: json) ?? false }
        coreTask = Task { [weak self] in
            for await next in feed.frames() {
                guard let self else { return }
                self.retryLocaleIfFailed()
                self.syncAdoptIfNeeded()
                guard self.core != next else { continue }
                let usageChanged = self.core.usage != next.usage
                self.core = next
                self.applyCoreRail()
                if usageChanged {
                    self.refreshUsage()
                    self.observeAlerts()
                }
            }
        }
        startLocaleSync()
        pushCoreContexts()
    }

    func wireTerminalHooks() {
        terminals.onPaneReady = { [weak self] tabId in
            self?.marksRevision &+= 1
            self?.pushCoreContexts()
            self?.mcpPaneReady(tabId)
        }
        terminals.onMarks = { [weak self] _ in self?.marksRevision &+= 1 }
        wireAlerts()
    }

    func stopCore() {
        coreTask?.cancel()
        coreTask = nil
        stopMcpWatch()
    }

    var corePaneFacts: CorePaneFacts {
        CorePaneFacts(
            paneKey: { [terminals] tab in terminals.paneId(tab.id) ?? tab.coreKey ?? tab.id },
            preset: { [weak self] tab in
                switch tab.source {
                case .shell: return "shell"
                case .changes: return "changes"
                case .files: return "files"
                case .log: return "log"
                case .session(let ref):
                    let p = self?.session(ref)?.provider ?? .claude
                    return p == .shell ? "shell" : p.rawValue
                }
            },
            parked: { [terminals] tab in terminals.isParked(tab.id) }
        )
    }

    public func pushCoreContexts() {
        restore.note(workspace.layout)
        mcpAgentsChanged()
        guard let feed = monitor.derived else { return }
        let railContext = CoreContexts.rail(workspace.layout, facts: corePaneFacts)
        let rail = CoreContexts.json(railContext)
        workspaceMirror.submit(CoreContexts.json(savedWorkspace(railContext)))
        if rail != lastContexts.rail {
            lastContexts.rail = rail
            feed.setRailContext(rail)
        }
        let inbox = CoreContexts.json(CoreContexts.inbox(snoozed: Array(monitor.state.snoozes.keys)))
        if inbox != lastContexts.inbox {
            lastContexts.inbox = inbox
            feed.setInboxContext(inbox)
        }
        let usage = CoreContexts.json(CoreContexts.usage(self.usage.query))
        if usage != lastContexts.usage {
            lastContexts.usage = usage
            feed.setUsageQuery(usage)
        }
        applyCoreRail()
    }

    var coreRailRefs: [String: SessionRef] {
        let facts = corePaneFacts
        var out: [String: SessionRef] = [:]
        for tab in workspace.layout.allTabs {
            guard let ref = tab.session, ref.isLocal else { continue }
            out[facts.paneKey(tab)] = ref
        }
        return out
    }

    func applyCoreRail() {
        let refs = coreRailRefs
        rail.setCore(CoreRailOverlay.facts(rows: core.railRows, header: core.header, refOf: { refs[$0] }))
    }

    func refreshInbox() {
        let hints = Dictionary(core.inbox.compactMap { i in i.terminalId.map { ($0, i) } }, uniquingKeysWith: { a, _ in a })
        scanPlans()
        let plans = localPlanProgress
        inbox.update(machineStates.map { m in
            InboxMachineInput(info: m.info, state: m.state, questions: hub.questions(machine: m.info.id), core: m.info.isLocal ? hints : [:], plans: m.info.isLocal ? plans : [:])
        })
    }

    public func noticeTarget(for ref: SessionRef) -> CoreInboxItem? {
        guard ref.isLocal, let item = core.inboxItem(forTerminal: ref.id), item.paneKey != nil else { return nil }
        return item
    }
}

struct CoreContextCache {
    var rail = ""
    var inbox = ""
    var usage = ""
}
