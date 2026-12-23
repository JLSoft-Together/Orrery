import Foundation
import OrreryBridge
import OrreryUI
import FeatureNotify
import FeatureWorkspace

extension AppModel {
    func wireAlerts() {
        alerts.budget = BudgetTracker(mark: defaults.string(forKey: BudgetTracker.key))
        settings.onNotifyTest = { [weak self] in
            guard let self, !self.monitor.isStale else { return false }
            self.monitor.send(.notifyTest)
            return true
        }
        terminals.onFinished = { [weak self] tabId, commands in self?.shellFinished(tabId: tabId, commands) }
    }

    func observeAlerts(now: Date = Date()) {
        guard !monitor.isStale else { return }
        observeContextWarn(now: now)
        observeBudget(core.usage, now: now)
    }

    private func observeContextWarn(now: Date) {
        let limit = settings.prefs.count("contextWarn")
        let state = monitor.state
        let samples = state.orderedTerminals.filter { $0.endedAt == nil }.map { t in
            (id: t.id, tokens: state.agents(of: t.id).first { $0.role == .main }?.contextTokens)
        }
        for id in alerts.context.crossed(samples, threshold: limit) {
            guard settings.prefs.flag("notifyContext"), let t = state.terminals[id], !isSnoozed(SessionRef(id: id)),
                  let tokens = samples.first(where: { $0.id == id })?.tokens else { continue }
            let name = shell.share.shownName(t.displayName)
            let notice = CoreNotice(
                tag: "ctxwarn:\(id)", title: L.f("c3.ctx.title", name), body: L.f("c3.ctx.body", tokens / 1000, limit / 1000),
                link: AlertLink.session(id).text, silent: true
            )
            deliver(notice, icon: .info, tone: .status(.waiting), cwd: t.cwd, kind: "error", now: now)
        }
    }

    func observeBudget(_ usage: CoreUsage?, now: Date) {
        guard let usage else { return }
        let limit = settings.prefs.count("budget")
        guard let level = alerts.budget.crossed(day: usage.detail.daily.last?.day, cost: usage.todayCost, limit: limit) else { return }
        defaults.set(alerts.budget.mark, forKey: BudgetTracker.key)
        let spent = MonitorAttention.usd(usage.todayCost)
        let notice = CoreNotice(
            tag: "budget", title: L.f("c3.budget.title", level), body: L.f(usage.todayUnpriced ? "c3.budget.bodyMin" : "c3.budget.body", spent, limit),
            link: AlertLink.usage.text, silent: true
        )
        deliver(notice, icon: .usage, tone: .status(level >= 100 ? .error : .waiting), cwd: nil, kind: nil, now: now)
    }

    func shellFinished(tabId: String, _ commands: [HubCommand], now: Date = Date()) {
        let prefs = settings.prefs
        guard prefs.flag("shellDone"), let c = ShellDoneRule.pick(commands, seconds: prefs.count("shellDoneSeconds")),
              let tab = workspace.layout.allTabs.first(where: { $0.id == tabId }),
              !(alerts.appActive() && paneInView(tabId)), let title = alerts.shellTitle else { return }
        let ok = c.exitCode == 0
        let place = shell.share.on ? "" : Format.lastPathComponent(tab.cwd) ?? ""
        Task { [weak self] in
            guard let text = await title(c), let self else { return }
            let notice = CoreNotice(tag: "shell:\(tabId)", title: text, body: place, link: AlertLink.tab(tabId).text, silent: true)
            self.deliver(notice, icon: ok ? .done : .error, tone: .status(ok ? .done : .error), cwd: tab.cwd, kind: ok ? "done" : "error", now: now)
        }
    }

    func paneInView(_ tabId: String) -> Bool {
        guard page == .workspace, let group = workspace.layout.groups.first(where: { g in g.tabs.contains { $0.id == tabId } }),
              group.active?.id == tabId else { return false }
        if let zoomed = workspace.zoomActiveId { return zoomed == group.id }
        if workspace.layout.tree?.frames.contains(where: { $0.folded && $0.keys.contains(group.id) }) == true { return false }
        return workspace.shownGroupIds.contains(group.id)
    }

    private func deliver(_ notice: CoreNotice, icon: Icon, tone: Tone, cwd: String?, kind: String?, now: Date) {
        guard settings.notifications, !settings.prefs.isQuiet(at: now) else { return }
        if let kind, !settings.notifyLevels.allows(cwd.map { worktrees.table.lookup($0)?.main ?? $0 }, kind: kind) { return }
        guard alerts.appActive() else {
            alerts.post?(notice)
            return
        }
        let link = notice.link.flatMap(AlertLink.init)
        showToast(ToastItem(icon, title: notice.title, message: notice.body.isEmpty ? nil : notice.body, tone: tone, actionTitle: L.s("notify.open")) { [weak self] in
            if let link { self?.openAlert(link) }
        })
    }

    @discardableResult
    public func openAlert(_ link: AlertLink) -> Bool {
        switch link {
        case .tab(let id):
            guard workspace.layout.allTabs.contains(where: { $0.id == id }) else { return false }
            page = .workspace
            reveal(id)
        case .session(let id):
            guard monitor.state.terminals[id] != nil else { return false }
            openSession(SessionRef(id: id))
        case .usage:
            page = .usage
        case .disk:
            page = .disk
        }
        return true
    }
}
