import AppKit
import Foundation
import OrreryBridge
import OrreryUI
import FeatureInbox
import FeatureWorkspace

extension AppModel {
    var adopt: AdoptController { paneRequests.adopt }

    func wireAdopt() {
        if adopt.listener == nil {
            adopt.listener = channels.listen { [weak self] event in self?.receiveAdopt(event) }
        }
        wireAdoptNotice()
    }

    func wireAdoptNotice() {
        notifier?.onAdopt = { [weak self] ref in self?.adoptFromNotice(ref) }
    }

    func syncAdoptIfNeeded() {
        guard !adopt.synced, !adopt.syncing else { return }
        adopt.syncing = true
        wireAdoptNotice()
        Task { [weak self] in await self?.syncAdopt() }
    }

    func syncAdopt() async {
        let revision = adopt.state.externalRevision
        let list = await channels.call(AdoptChannel.name, AdoptChannel.list())
        let flows = await channels.call(AdoptChannel.name, AdoptChannel.flows())
        adopt.syncing = false
        guard case .success(let l) = list, AdoptChannel.errorCode(l) == nil,
              case .success(let f) = flows, AdoptChannel.errorCode(f) == nil
        else { return }
        adopt.synced = true
        adopt.state.seedFlows((f["flows"]?.array ?? []).compactMap(AdoptFlow.parse))
        if adopt.state.seedExternal(AdoptChannel.ids(l["external"]), ifRevision: revision) { adoptExternalChanged() }
    }

    func receiveAdopt(_ event: ChannelEvent) {
        guard event.name == AdoptChannel.event else { return }
        adoptStep(adopt.state.apply(event.payload))
    }

    func adoptExternalChanged() {
        let ids = adopt.state.external
        if rail.external != ids { rail.external = ids }
        if inbox.external != ids { inbox.external = ids }
    }

    func isExternal(_ ref: SessionRef) -> Bool {
        ref.isLocal && adopt.state.external.contains(ref.id)
    }

    func adoptName(_ terminalId: String, fallback: String) -> String {
        shell.share.shown(session(SessionRef(id: terminalId))?.displayName ?? (fallback.isEmpty ? terminalId : fallback))
    }

    func adoptFromNotice(_ ref: SessionRef) {
        guard ref.isLocal else { return }
        NSApp?.activate()
        NSApp?.windows.first { $0.canBecomeMain }?.makeKeyAndOrderFront(nil)
        Task { [weak self] in await self?.askAdopt(ref) }
    }

    func startAdopt(_ ref: SessionRef) {
        Task { [weak self] in await self?.askAdopt(ref) }
    }

    func askAdopt(_ ref: SessionRef) async {
        let id = ref.id
        guard ref.isLocal, !adopt.starting.contains(id), adopt.state.liveFlow(for: id) == nil else { return }
        shell.closeInbox()
        adopt.starting.insert(id)
        adopt.latestAsk += 1
        let ask = adopt.latestAsk
        let reply = await channels.call(AdoptChannel.name, AdoptChannel.start(id))
        adopt.starting.remove(id)
        guard ask == adopt.latestAsk else { return }
        switch reply {
        case .failure:
            adoptFailed(id, fallback: "", code: "unavailable")
        case .success(let value):
            switch AdoptStarted.parse(value) {
            case .failure(let error): adoptFailed(id, fallback: "", code: error.code)
            case .success(let started): presentAdopt(started)
            }
        }
    }

    private func presentAdopt(_ started: AdoptStarted) {
        let name = adoptName(started.terminalId, fallback: started.title)
        var used = false
        presentConfirm(ConfirmRequest(
            icon: .jump, title: AdoptCopy.title(started.plan, name: name), message: AdoptCopy.body(started.plan, fresh: started.fresh),
            confirmTitle: AdoptCopy.confirm(started.plan), destructive: false
        ) { [weak self] in
            guard !used else { return }
            used = true
            self?.overlay = nil
            Task { await self?.confirmAdopt(started) }
        })
    }

    func confirmAdopt(_ started: AdoptStarted) async {
        switch await channels.call(AdoptChannel.name, AdoptChannel.confirm(started)) {
        case .failure:
            adoptFailed(started.terminalId, fallback: started.title, code: "unavailable")
        case .success(let value):
            if let code = AdoptChannel.errorCode(value) {
                adoptFailed(started.terminalId, fallback: started.title, code: code)
            } else {
                adoptStep(adopt.state.apply(value))
            }
        }
    }

    func cancelAdopt(_ flow: String) {
        Task { [weak self] in
            guard let self else { return }
            switch await self.channels.call(AdoptChannel.name, AdoptChannel.cancel(flow)) {
            case .failure:
                self.showToast(ToastItem(.error, title: L.s("adopt.r.other"), tone: .status(.error)))
            case .success(let value):
                if AdoptChannel.errorCode(value) == nil { self.adoptStep(self.adopt.state.apply(value)) }
            }
        }
    }

    private func adoptFailed(_ terminalId: String, fallback: String, code: String) {
        let title = AdoptCopy.failed(name: adoptName(terminalId, fallback: fallback), code: code)
        showToast(ToastItem(.error, title: title, tone: .status(.error)))
    }

    func adoptStep(_ step: AdoptStep) {
        switch step {
        case .none, .live:
            break
        case .external:
            adoptExternalChanged()
        case .open(let flow):
            adoptExternalChanged()
            openAdopted(flow)
        case .canceled(let flow):
            showToast(ToastItem(.info, title: L.f("adopt.canceled", adoptName(flow.terminalId, fallback: flow.title))))
        case .failed(let flow):
            adoptFailed(flow.terminalId, fallback: flow.title, code: flow.reason ?? "")
        }
    }

    private func openAdopted(_ flow: AdoptFlow) {
        guard let provider = Provider(rawValue: flow.preset), provider == .claude || provider == .codex,
              flow.cwd.hasPrefix("/"), !flow.sessionId.isEmpty
        else { return adoptFailed(flow.terminalId, fallback: flow.title, code: "provider") }
        let command = flow.fresh ? provider.rawValue : HistoryResumePlan.command(provider: provider, sessionId: flow.sessionId)
        guard AgentCommand.isSafe(command) else { return adoptFailed(flow.terminalId, fallback: flow.title, code: "provider") }
        let name = adoptName(flow.terminalId, fallback: flow.title)
        let old = workspace.layout.allTabs.filter { $0.session == SessionRef(id: flow.terminalId) }.map(\.id)
        if let first = old.first { workspace.layout.activate(first) }
        page = .workspace
        let title = flow.title.isEmpty ? L.s("launch.agent.\(flow.preset)") : flow.title
        let id = workspace.layout.openShell(title: title, cwd: flow.cwd, command: command)
        if !old.isEmpty { gate(.close(old)) }
        if terminals.hub != nil {
            _ = terminals.view(for: id, cwd: flow.cwd, command: command, palette: theme.terminalPalette)
        }
        touchFocusedProject()
        showToast(ToastItem(.done, title: L.f("adopt.done", name)))
    }
}
