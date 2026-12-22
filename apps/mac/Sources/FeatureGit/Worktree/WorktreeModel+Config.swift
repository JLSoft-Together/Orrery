import Foundation
import OrreryBridge
import OrreryUI

extension WorktreeModel {
    private func current(_ mine: Int, _ flowMine: Int) -> Bool {
        mine == seq && flowMine == flow && open
    }

    private func release(_ mine: Int) {
        if mine == seq { busy = nil }
    }

    private func config(_ root: String) async -> Result<WorktreeConfig, CoreOpError> {
        await request("ccm:wt-config", ["dir": .string(root)]).map(WorktreeConfig.parse)
    }

    func offerSetup(branch: String, path: String, mine: Int) async -> GitNote? {
        let flowMine = flow
        let reply = await config(repo)
        guard current(mine, flowMine) else { return nil }
        switch reply {
        case .failure(let e):
            return GitNote(text: L.f("m12.wt.setup.unread", path, errorText(e)), error: true)
        case .success(let c):
            if !c.errors.isEmpty { return GitNote(text: L.f("m12.wt.cfg.invalid", c.errors.joined(separator: ", ")), error: true) }
            if !c.setup.isEmpty { setupOffer = SetupOffer(branch: branch, path: path, commands: c.setup) }
            return nil
        }
    }

    public func skipSetup() {
        guard busy == nil, let offer = setupOffer else { return }
        setupOffer = nil
        note = GitNote(text: L.f("m12.wt.setup.skipped", offer.path), error: false)
    }

    public func runSetup() async {
        guard busy == nil, let offer = setupOffer, let openTerminal, WorktreeScript.runnable(offer.commands) else { return }
        let mine = seq
        let flowMine = flow
        busy = .setup
        note = nil
        let fresh = await config(repo)
        guard current(mine, flowMine) else { return release(mine) }
        guard case .success(let c) = fresh else {
            release(mine)
            if case .failure(let e) = fresh { note = GitNote(text: L.f("m12.wt.setup.unread", offer.path, errorText(e)), error: true) }
            return
        }
        guard c.setup == offer.commands else { return setupChanged(offer, c.setup, mine) }
        if !c.setupApproved {
            let reply = await request("ccm:wt-approve", ["dir": .string(repo), "kind": .string("setup")])
            guard current(mine, flowMine) else { return release(mine) }
            switch reply {
            case .failure(let e):
                release(mine)
                let why = e.cancelled ? L.f("m12.wt.setup.cancelled", offer.path) : L.f("m12.wt.setup.failed", offer.path, errorText(e))
                note = GitNote(text: why, error: !e.cancelled)
                return
            case .success(let v):
                let approved = v["commands"]?.array?.compactMap(\.string) ?? []
                guard approved == offer.commands else { return setupChanged(offer, approved, mine) }
            }
        }
        release(mine)
        setupOffer = nil
        close()
        openTerminal(offer.path, L.f("m12.wt.setup.tab", offer.branch), WorktreeScript.join(offer.commands))
    }

    private func setupChanged(_ offer: SetupOffer, _ commands: [String], _ mine: Int) {
        release(mine)
        setupOffer = commands.isEmpty ? nil : SetupOffer(branch: offer.branch, path: offer.path, commands: commands)
        note = GitNote(text: L.f("m12.wt.setup.changed", offer.path), error: true)
    }

    private func cleanupCheck(_ item: CleanupItem) async -> Result<[String], CoreOpError> {
        await request("ccm:wt-cleanup", ["dir": .string(item.root), "branch": .string(item.branch), "phase": .string("check")])
            .map { $0["cleanup"]?.array?.compactMap(\.string) ?? [] }
    }

    func prepareRemoval(_ rows: [WorktreeRow], sweep: Bool, kind: WorktreeBusy) async {
        let mine = seq
        let flowMine = flow
        busy = kind
        note = nil
        var items: [CleanupItem] = []
        for row in rows {
            guard let branch = row.branch else { continue }
            var item = CleanupItem(path: row.path, root: row.root, branch: branch, commands: [])
            let reply = await cleanupCheck(item)
            guard current(mine, flowMine) else { return release(mine) }
            switch reply {
            case .failure(let e):
                release(mine)
                note = GitNote(text: L.f("m12.wt.cleanup.checkFailed", row.name, errorText(e)), error: true)
                return
            case .success(let commands):
                item.commands = commands
                items.append(item)
            }
        }
        release(mine)
        let offer = CleanupOffer(items: items, sweep: sweep)
        if offer.withCommands.isEmpty {
            await removePaths(items.map(\.path), as: kind)
        } else {
            cleanupOffer = offer
        }
    }

    public func cancelCleanup() {
        guard busy == nil, let offer = cleanupOffer else { return }
        cleanupOffer = nil
        note = GitNote(text: L.f("m12.wt.cleanup.cancelled", offer.items.map(\.path).joined(separator: ", ")), error: false)
    }

    public func confirmCleanup() async {
        guard busy == nil, let offer = cleanupOffer, offer.withCommands.allSatisfy({ WorktreeScript.runnable($0.commands) }) else { return }
        let targets = offer.items.map(\.path)
        guard !blockedByUnsaved(targets) else { return }
        let mine = seq
        let flowMine = flow
        busy = offer.sweep ? .sweep : .remove(targets.first ?? "")
        note = nil
        var ready: [String] = []
        var cleaned = false
        var problem: GitNote?
        for item in offer.items {
            guard list.contains(where: { $0.path == item.path && canRemove($0) }) else { continue }
            if item.commands.isEmpty {
                ready.append(item.path)
                continue
            }
            let fresh = await cleanupCheck(item)
            guard current(mine, flowMine) else { return release(mine) }
            guard case .success(let commands) = fresh else {
                if case .failure(let e) = fresh { problem = GitNote(text: L.f("m12.wt.cleanup.checkFailed", item.branch, errorText(e)), error: true) }
                break
            }
            guard commands == item.commands else {
                problem = GitNote(text: L.f("m12.wt.cleanup.changed", item.path), error: true)
                break
            }
            let ran = await request("ccm:wt-cleanup", ["dir": .string(item.root), "branch": .string(item.branch), "phase": .string("run")])
            guard current(mine, flowMine) else { return release(mine) }
            switch ran {
            case .success:
                cleaned = true
                ready.append(item.path)
            case .failure(let e):
                problem = e.cancelled
                    ? GitNote(text: L.f("m12.wt.cleanup.cancelled", item.path), error: false)
                    : GitNote(text: L.f("m12.wt.cleanup.failed", item.path, errorText(e)), error: true)
            }
            if problem != nil { break }
        }
        cleanupOffer = nil
        release(mine)
        if ready.isEmpty {
            note = problem ?? GitNote(text: L.s("m12.wt.cleanup.nothing"), error: true)
            await scan(ask: false)
            return
        }
        await removePaths(ready, as: offer.sweep ? .sweep : .remove(ready[0]), cleaned: cleaned, before: problem)
    }
}
