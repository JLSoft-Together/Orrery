import Foundation
import OrreryBridge
import OrreryUI

public enum WorktreeKind: String, Sendable {
    case setup, cleanup
}

extension WorktreeModel {
    public func toggleConfig() {
        configSeq += 1
        note = nil
        guard config == nil else {
            config = nil
            return
        }
        config = .loading
        Task { await loadConfig() }
    }

    public func loadConfig() async {
        guard config != nil, !repo.isEmpty else { return }
        configSeq += 1
        let mine = configSeq
        let repoAt = seq
        let reply = await request("ccm:wt-config", ["dir": .string(repo)])
        guard mine == configSeq, repoAt == seq, config != nil else { return }
        switch reply {
        case .success(let v): config = .ready(WorktreeConfig.parse(v))
        case .failure(let e): config = .failed(e)
        }
    }

    public func suggestConfig() async {
        guard busy == nil, let shown = config?.value, !shown.exists else { return }
        let repoAt = seq
        busy = .config
        note = nil
        let reply = await request("ccm:wt-suggest", ["dir": .string(repo)])
        guard repoAt == seq else { return }
        busy = nil
        switch reply {
        case .success(let v):
            note = GitNote(text: L.f("n2.wt.cfg.created", v["path"]?.string ?? ""), error: false)
            await loadConfig()
        case .failure(let e):
            if !e.cancelled { note = GitNote(text: errorText(e), error: true) }
        }
    }

    public func approveConfig(_ kind: WorktreeKind) async {
        guard busy == nil, let shown = config?.value, shown.pending(kind), WorktreeScript.runnable(shown.commands(kind)) else { return }
        let repoAt = seq
        let commands = shown.commands(kind)
        busy = .config
        note = nil
        let fresh = await request("ccm:wt-config", ["dir": .string(repo)])
        guard repoAt == seq else { return }
        guard case .success(let v) = fresh, WorktreeConfig.parse(v).commands(kind) == commands else {
            busy = nil
            note = GitNote(text: L.s("n2.wt.cfg.changed"), error: true)
            await loadConfig()
            return
        }
        let reply = await request("ccm:wt-approve", ["dir": .string(repo), "kind": .string(kind.rawValue)])
        guard repoAt == seq else { return }
        busy = nil
        switch reply {
        case .success(let v):
            let approved = v["commands"]?.array?.compactMap(\.string) ?? []
            note = approved == commands ? GitNote(text: L.s("n2.wt.cfg.done"), error: false) : GitNote(text: L.s("n2.wt.cfg.changed"), error: true)
            await loadConfig()
        case .failure(let e):
            if !e.cancelled { note = GitNote(text: errorText(e), error: true) }
        }
    }
}
