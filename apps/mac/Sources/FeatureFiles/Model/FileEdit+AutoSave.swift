import Foundation
import OrreryBridge

extension FileEdit {
    public var autosaveArmed: Bool { autosaveTask != nil }

    func cancelAutosave() {
        autosaveTask?.cancel()
        autosaveTask = nil
    }

    private func setTimer(_ trigger: AutoSaveTrigger, _ prefs: AutoSavePrefs) {
        cancelAutosave()
        autosaveTask = Task { [weak self] in
            try? await Task.sleep(for: .milliseconds(prefs.delayMs))
            guard !Task.isCancelled, let self else { return }
            self.autosaveTask = nil
            self.autosave(trigger)
        }
    }

    func armAutosave() {
        guard alive else { return }
        let prefs = autoSave()
        let dirty = session.state.dirty
        if let trigger = pendingTrigger, prefs.isOn, dirty {
            setTimer(trigger, prefs)
            return
        }
        pendingTrigger = nil
        if prefs.accepts(.delay), dirty { setTimer(.delay, prefs) } else { cancelAutosave() }
    }

    func autosave(_ trigger: AutoSaveTrigger) {
        let prefs = autoSave()
        guard alive, prefs.accepts(trigger) else { return }
        let s = session.state
        if s.dirty, composing() {
            pendingTrigger = trigger
            setTimer(trigger, prefs)
            return
        }
        pendingTrigger = nil
        let held = isConflict || note == .gone || blocked || confirm != nil || leave != nil || !waiters.isEmpty
        let busy = trigger != .delay && !retriedBusy && note == .failed(SaveOutcome.busyKey)
        guard !held, !s.failed || busy, !s.saving, s.dirty else { return }
        retriedBusy = retriedBusy || busy
        save(auto: true)
    }
}

extension FileEdit {
    static let maxHits = TextSearch.maxMatches

    func find(_ text: String) {
        query = text
        findTask?.cancel()
        runFind()
        if hits.indices.contains(hitCursor) { editor.reveal(hits[hitCursor]) }
    }

    func scheduleFind() {
        findTask?.cancel()
        guard !query.isEmpty else { return }
        findTask = Task { [weak self] in
            try? await Task.sleep(for: .milliseconds(250))
            guard !Task.isCancelled else { return }
            self?.runFind()
        }
    }

    private func runFind() {
        hits = editor.ranges(of: query, max: Self.maxHits)
        let caret = editor.caret
        hitCursor = hits.firstIndex { $0.location >= caret } ?? 0
    }

    func step(_ delta: Int) {
        findTask?.cancel()
        let fresh = editor.ranges(of: query, max: Self.maxHits)
        if fresh != hits { hits = fresh }
        guard !hits.isEmpty else { return }
        hitCursor = ((hitCursor + delta) % hits.count + hits.count) % hits.count
        editor.reveal(hits[hitCursor])
    }
}
