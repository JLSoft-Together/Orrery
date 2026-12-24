import AppKit
import OrreryBridge
import OrreryUI
import FeatureRail
import FeatureOrbit
import FeatureUsage

public struct ConfirmRequest {
    public var icon: Icon
    public var title: String
    public var message: String
    public var confirmTitle: String
    public var destructive: Bool
    public var run: () -> Void
}

extension AppModel {
    func refreshMonitorPages(_ machines: [MachineState]) {
        let alive = Set(machines.flatMap { m in m.state.terminals.keys.map { SessionPins.key(SessionRef(machine: m.info.id, id: $0)) } })
        if !monitor.isStale, !alive.isEmpty { pins.prune(alive: alive) }
        orbit.stuckMinutes = defaults.object(forKey: "ccm.stuckMin") as? Int ?? 10
        orbit.update(machines.map { OrbitMachineInput(info: $0.info, state: $0.state) }, pins: pins.keys)
        refreshUsage()
    }

    func refreshUsage() {
        let s = monitor.state
        usage.update(limits: s.limits, codexLimits: s.codexLimits, usage: s.usage, cwds: s.orderedTerminals.compactMap(\.cwd), core: core.usage)
    }

    public func show(_ next: AppPage) {
        if next == .orbit && !orbitEnabled { return }
        page = page == next ? .workspace : next
    }

    public func showOrbit(select ref: SessionRef?) {
        guard orbitEnabled else { return }
        page = .orbit
        if let ref, orbit.selected != ref { orbit.select(ref) }
    }

    public var orbitActions: OrbitActions {
        OrbitActions(
            open: { [weak self] in self?.openSession($0) },
            viewChanges: { [weak self] in self?.viewDiff($0) },
            menu: { [weak self] in self?.sessionMenu($0) ?? [] },
            rename: { [weak self] in self?.rename($0, alias: $1) },
            togglePin: { [weak self] in self?.togglePin($0) },
            stop: { [weak self] in self?.requestStop($0) },
            dismiss: { [weak self] in self?.dismiss($0) },
            note: { [weak self] in self?.beginNote($0) },
            snooze: { [weak self] in self?.snooze($0, minutes: $1) },
            openWorkspace: { [weak self] in self?.openWorkspaceFromMonitor() },
            jump: { [weak self] in self?.jumpToExternalTerminal($0) ?? false },
            openFile: { [weak self] in self?.openSensitiveFile($0, $1) },
            ignoreSensitive: { [weak self] in self?.ignoreSensitive($0, $1) }
        )
    }

    public func sessionMenu(_ ref: SessionRef) -> [MenuEntry] {
        guard let t = session(ref) else { return [] }
        let local = ref.isLocal
        let pinned = pins.isPinned(ref)
        let open = workspace.layout.allTabs.filter { $0.session == ref }.count
        var out: [MenuEntry] = [
            MenuEntry(id: "open", title: L.s("orbit.action.open"), icon: .openPane) { [weak self] in self?.openSession(ref) },
            MenuEntry(id: "beside", title: L.s("rail.menu.beside"), icon: .split) { [weak self] in self?.openBeside(ref) },
            MenuEntry(id: "detail", title: L.s("orbit.action.detail"), icon: .orbit) { [weak self] in self?.showOrbit(select: ref) },
            MenuEntry(id: "rename", title: L.s("orbit.action.rename"), icon: .rename, disabled: !local) { [weak self] in self?.beginRename(ref) },
            MenuEntry(id: "pin", title: L.s(pinned ? "orbit.action.unpin" : "orbit.action.pin"), icon: .pin) { [weak self] in self?.togglePin(ref) },
            MenuEntry(id: "star", title: L.s("orbit.action.star"), icon: .star, disabled: !local) { [weak self] in self?.toggleFavorite(ref) },
        ]
        if !orbitEnabled { out.removeAll { $0.id == "detail" } }
        if isExternal(ref) {
            out.insert(MenuEntry(id: "adopt", title: L.s("adopt.open"), icon: .jump, help: L.s("adopt.tip")) { [weak self] in self?.startAdopt(ref) }, at: 1)
        }
        out += signalEntries(ref, t)
        out += regroupEntries(ref)
        out += agentEntries(ref, t)
        if local, (t.diff?.files ?? 0) > 0 {
            out.append(MenuEntry(id: "changes", title: L.f("orbit.viewChanges", t.diff?.files ?? 0), icon: .diff) { [weak self] in self?.viewDiff(ref) })
            out.append(MenuEntry(id: "turnReview", title: L.s("m14.turn.menu"), icon: .history) { [weak self] in self?.openTurnReview(ref) })
        }
        if let cwd = t.cwd {
            out.append(MenuEntry(id: "copyCwd", title: L.s("orbit.action.copyCwd"), icon: .copy, separatorBefore: true) { [weak self] in self?.copyNotice(cwd) })
            if local { out.append(MenuEntry(id: "reveal", title: L.s("rail.menu.reveal"), icon: .folder) { [weak self] in self?.revealFolder(cwd) }) }
        }
        out.append(MenuEntry(id: "copyId", title: L.s("orbit.action.copyId"), icon: .copy) { [weak self] in self?.copyNotice(t.id) })
        if open > 0 {
            out.append(MenuEntry(id: "close", title: L.f("orbit.action.closePanes", open), icon: .close, separatorBefore: true) { [weak self] in self?.requestClosePanes(ref) })
        }
        if local, canStop(t) {
            out.append(MenuEntry(id: "stop", title: L.s("orbit.action.stop"), icon: .stop, destructive: true, separatorBefore: open == 0) { [weak self] in self?.requestStop(ref) })
        }
        if local, t.isEnded {
            out.append(MenuEntry(id: "dismiss", title: L.s("orbit.action.dismiss"), icon: .close, separatorBefore: open == 0) { [weak self] in self?.dismiss(ref) })
        }
        return out
    }

    public func projectMenu(_ ref: SessionRef) -> [MenuEntry] {
        guard let t = session(ref), let cwd = t.cwd else { return [] }
        let starred = monitor.state.favorites.contains { $0.dir == cwd }
        return [
            MenuEntry(id: "star", title: L.s(starred ? "orbit.action.unstar" : "orbit.action.star"), icon: .star, disabled: !ref.isLocal) { [weak self] in self?.toggleFavorite(ref) },
            MenuEntry(id: "files", title: L.s("cmd.files"), icon: .folder, disabled: !ref.isLocal) { [weak self] in self?.openTool(.files, cwd: cwd) },
            MenuEntry(id: "changes", title: L.s("cmd.changes"), icon: .diff, disabled: !ref.isLocal) { [weak self] in self?.openTool(.changes, cwd: cwd) },
            MenuEntry(id: "copyPath", title: L.s("orbit.action.copyCwd"), icon: .copy, separatorBefore: true) { [weak self] in self?.copyNotice(cwd) },
        ]
    }

    func openSensitiveFile(_ ref: SessionRef, _ hit: SensitiveHit) {
        guard ref.isLocal, hit.canOpen, let root = hit.project, let file = hit.file else { return }
        openPaletteFile(file, root: root)
    }

    func ignoreSensitive(_ ref: SessionRef, _ hit: SensitiveHit) {
        guard ref.isLocal, let project = hit.project else { return }
        monitor.send(.sensitiveIgnore(project: project, rule: hit.rule, on: true))
        orbit.ignoreSensitive(hit)
    }

    func copyNotice(_ text: String) {
        if Self.copy(text) { orbit.flash(L.s("orbit.copied")) } else { orbit.flash(L.s("orbit.copyFailed"), error: true) }
    }

    func beginRename(_ ref: SessionRef) {
        if page == .orbit { orbit.beginRename(ref) } else { rail.beginRename(ref) }
    }

    public func rename(_ ref: SessionRef, alias: String?) {
        guard ref.isLocal else { return }
        monitor.send(.alias(terminalId: ref.id, alias: alias))
    }

    public func togglePin(_ ref: SessionRef) {
        pins.toggle(ref)
        refresh()
    }

    func toggleFavorite(_ ref: SessionRef) {
        guard ref.isLocal else { return }
        monitor.send(.favoriteToggle(terminalId: ref.id))
    }

    public func dismiss(_ ref: SessionRef) {
        guard ref.isLocal, session(ref)?.isEnded == true else { return }
        monitor.send(.dismiss(terminalId: ref.id))
    }

    public func requestStop(_ ref: SessionRef) {
        guard ref.isLocal, let t = session(ref), canStop(t), let pid = t.processId else { return }
        presentConfirm(ConfirmRequest(
            icon: .stop, title: L.s("orbit.stop.title"), message: L.f("orbit.stop.message", t.displayName, pid),
            confirmTitle: L.s("orbit.action.stop"), destructive: true
        ) { [weak self] in
            self?.overlay = nil
            _ = self?.processes.terminate(pid: pid)
        })
    }

    public func requestClosePanes(_ ref: SessionRef) {
        let tabs = workspace.layout.allTabs.filter { $0.session == ref }
        guard !tabs.isEmpty else { return }
        presentConfirm(ConfirmRequest(
            icon: .close, title: L.s("orbit.close.title"), message: L.f("orbit.close.message", tabs.count, session(ref)?.displayName ?? ref.id),
            confirmTitle: L.s("orbit.close.confirm"), destructive: true
        ) { [weak self] in
            self?.overlay = nil
            self?.gate(.close(tabs.map(\.id)))
        })
    }

    func canStop(_ t: TerminalSession) -> Bool {
        guard !monitor.isStale, !monitor.fromCache, !t.isEnded, let pid = t.processId else { return false }
        return ProcessGuard.allows(pid)
    }

    @discardableResult
    static func copy(_ text: String) -> Bool {
        NSPasteboard.general.clearContents()
        return NSPasteboard.general.setString(text, forType: .string)
    }
}
