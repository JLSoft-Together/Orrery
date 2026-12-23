import Foundation
import OrreryBridge
import OrreryUI
import FeatureOrbit

extension AppModel {
    public func snooze(_ ref: SessionRef, minutes: Int?) {
        guard ref.isLocal, let t = session(ref) else { return }
        if minutes != nil, !SnoozeRules.allowed(t) { return }
        monitor.send(.snooze(terminalId: ref.id, minutes: minutes))
        refresh()
    }

    public func isSnoozed(_ ref: SessionRef) -> Bool {
        guard let t = session(ref), let s = state(of: ref.machine) else { return false }
        return SnoozeRules.isSnoozed(t, in: s.snoozes, now: clock.now)
    }

    public func beginNote(_ ref: SessionRef) {
        guard ref.isLocal, let t = session(ref) else { return }
        noteDraft = t.note ?? ""
        overlay = .note(ref)
    }

    public func saveNote() {
        guard case .note(let ref) = overlay else { return }
        overlay = nil
        guard let t = session(ref) else { return }
        let next = NoteRules.clean(noteDraft)
        if next != t.note { monitor.send(.note(terminalId: ref.id, note: next)) }
    }

    public func deleteNote() {
        guard case .note(let ref) = overlay else { return }
        overlay = nil
        if session(ref)?.note != nil { monitor.send(.note(terminalId: ref.id, note: nil)) }
    }

    func signalEntries(_ ref: SessionRef, _ t: TerminalSession) -> [MenuEntry] {
        guard ref.isLocal else { return [] }
        var out = [MenuEntry(id: "note", title: L.s(t.note == nil ? "note.add" : "note.edit"), icon: .comment) { [weak self] in self?.beginNote(ref) }]
        if isSnoozed(ref) {
            out.append(MenuEntry(id: "unsnooze", title: L.s("snooze.clear"), icon: .snooze) { [weak self] in self?.snooze(ref, minutes: nil) })
        } else if SnoozeRules.allowed(t) {
            for m in SnoozeRules.choices {
                out.append(MenuEntry(id: "snooze\(m)", title: L.s("snooze.\(m)"), icon: .snooze) { [weak self] in self?.snooze(ref, minutes: m) })
            }
        }
        return out
    }

    public func bulkMenu(_ refs: [SessionRef]) -> [MenuEntry] {
        guard refs.count > 1 else { return [] }
        let unpinned = refs.filter { !pins.isPinned($0) }
        let tabs = workspace.layout.allTabs.filter { tab in tab.session.map(refs.contains) ?? false }
        let snoozable = refs.filter { ref in ref.isLocal && session(ref).map(SnoozeRules.allowed) == true && !isSnoozed(ref) }
        var out: [MenuEntry] = []
        if !unpinned.isEmpty {
            out.append(MenuEntry(id: "pinAll", title: L.f("bulk.pin", unpinned.count), icon: .pin) { [weak self] in self?.setPinned(unpinned, true) })
        }
        let pinned = refs.filter { pins.isPinned($0) }
        if !pinned.isEmpty {
            out.append(MenuEntry(id: "unpinAll", title: L.f("bulk.unpin", pinned.count), icon: .pin) { [weak self] in self?.setPinned(pinned, false) })
        }
        if !snoozable.isEmpty {
            out.append(MenuEntry(id: "snoozeAll", title: L.f("bulk.snooze", snoozable.count), icon: .snooze) { [weak self] in
                for r in snoozable { self?.snooze(r, minutes: 15) }
            })
        }
        out += regroupBulkEntries(refs)
        out.append(MenuEntry(id: "closeAll", title: L.f("bulk.close", tabs.count), icon: .close, disabled: tabs.isEmpty, destructive: true, separatorBefore: true) { [weak self] in
            self?.requestCloseTabs(tabs.map(\.id), sessions: refs.count)
        })
        out.append(MenuEntry(id: "clearSelection", title: L.s("bulk.clear"), icon: .close) { [weak self] in self?.rail.clearSelection() })
        return out
    }

    func setPinned(_ refs: [SessionRef], _ pinned: Bool) {
        for r in refs { pins.set(r, pinned: pinned) }
        refresh()
    }

    public func movePin(_ source: SessionRef, to target: SessionRef) {
        guard pins.isPinned(source), pins.isPinned(target) else { return }
        pins.move(source, to: target)
        refresh()
    }

    func requestCloseTabs(_ ids: [String], sessions: Int) {
        guard !ids.isEmpty else { return }
        presentConfirm(ConfirmRequest(
            icon: .close, title: L.s("bulk.close.title"), message: L.f("bulk.close.message", ids.count, sessions),
            confirmTitle: L.s("orbit.close.confirm"), destructive: true
        ) { [weak self] in
            self?.overlay = nil
            self?.gate(.close(ids))
        })
    }

    public func appResigned() {
        syncPresence()
        away.leave(now: Date(), limit: monitor.state.limits?.fiveHour?.usedPct)
    }

    func returnFromAway() {
        let inputs = machineStates.map { OrbitMachineInput(info: $0.info, state: $0.state) }
        if let s = away.back(now: Date(), inputs: inputs, limit: monitor.state.limits?.fiveHour?.usedPct) { awaySummary = s }
    }

    func observeAway(_ machines: [MachineState]) {
        away.observe(machines.map { OrbitMachineInput(info: $0.info, state: $0.state) })
    }

    public var portConflicts: [PortConflict] {
        let now = clock.now
        return monitor.state.portConflicts
            .filter { $0.fresh(at: now) && !dismissedConflicts.contains($0.id) }
            .sorted { $0.at > $1.at }
    }

    public func viewConflict(_ c: PortConflict) {
        let id = c.holder?.sessionId.flatMap { monitor.state.terminals[$0] != nil ? $0 : nil } ?? c.sessionId
        guard monitor.state.terminals[id] != nil else { return }
        showOrbit(select: SessionRef(id: id))
    }

    public func ignoreConflict(_ c: PortConflict) {
        dismissedConflicts.insert(c.id)
    }

    public func toggleCompact() {
        compact.toggle()
        if compact { overlay = nil }
    }

    public func openFromCompact(_ ref: SessionRef) {
        compact = false
        openSession(ref)
    }
}
