import Foundation
import OrreryBridge
import FeatureWorkspace

extension AppModel {
    func planRequest(_ t: TerminalSession, watch: Bool, activityCount: Int = 0) -> PlanRequest? {
        guard let cwd = t.cwd, !cwd.isEmpty, t.provider != .shell, t.provider != .deepseek else { return nil }
        return PlanRequest(id: t.id, codex: t.provider == .codex, cwd: cwd, watch: watch, stamp: "\(t.status.rawValue)|\(t.lastActivityAt ?? "")|\(activityCount)")
    }

    func scanPlans() {
        planFeed.bind(channels)
        if planFeed.onProgress == nil { planFeed.onProgress = { [weak self] in self?.refreshInbox() } }
        let state = monitor.state
        let requests = state.orderedTerminals.filter { !$0.isEnded }.compactMap { planRequest($0, watch: false) }
        planFeed.scan(requests, live: Set(state.terminals.keys))
    }

    public var localPlanProgress: [String: PlanProgress] {
        var out: [String: PlanProgress] = [:]
        let state = monitor.state
        for id in planFeed.logs.keys {
            let stale = state.terminals[id]?.isEnded ?? true || monitor.isStale
            if let p = planFeed.progress(for: id, stale: stale) { out[id] = p }
        }
        return out
    }

    public func chatItems(_ ref: SessionRef) -> [ChatItem] {
        let state = self.state(of: ref.machine) ?? MonitorState()
        let session = state.terminals[ref.id]
        let activity = state.activity(of: ref.id)
        let base = ChatTimeline.build(session: session, agents: state.agents(of: ref.id), activity: activity)
        guard ref.isLocal else { return base }
        let stale = session?.isEnded ?? true || monitor.isStale
        let turns = ChatTurnCards.make(planFeed.turns(for: ref.id, stale: stale), activity: activity, base: base)
        return ChatTimeline.inserting(turns, into: base)
    }

    func planStamp(_ ref: SessionRef) -> String {
        guard ref.isLocal, let t = monitor.state.terminals[ref.id] else { return "" }
        return planRequest(t, watch: true, activityCount: monitor.state.activity(of: ref.id).count)?.stamp ?? ""
    }

    public func refreshPlan(_ ref: SessionRef) async {
        guard ref.isLocal, let t = monitor.state.terminals[ref.id] else { return }
        planFeed.bind(channels)
        guard let r = planRequest(t, watch: true, activityCount: monitor.state.activity(of: ref.id).count) else { return }
        await planFeed.refresh(r)
    }
}
