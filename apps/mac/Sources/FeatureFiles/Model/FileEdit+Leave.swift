import Foundation

extension FileEdit {
    func guardLeave(_ to: EditLeave) {
        if to != .tab { closer = nil }
        guard state.dirty else {
            proceed(to)
            return
        }
        leave = to
        leaveBlocked = false
        leaveAfterSave = state.saving
        cancelAutosave()
    }

    func proceed(_ to: EditLeave) {
        guard alive else { return }
        let done = to == .tab ? closer : nil
        closer = nil
        leave = nil
        clearDraft()
        detach()
        onProceed(to)
        done?()
    }

    public func leaveSave() {
        guard let to = leave else { return }
        if isConflict {
            leaveBlocked = true
            return
        }
        leaveBlocked = false
        if !state.dirty, !state.saving {
            proceed(to)
            return
        }
        leaveAfterSave = true
        save()
    }

    public func leaveDiscard() {
        if let to = leave { proceed(to) }
    }

    public func leaveCancel() {
        leave = nil
        leaveBlocked = false
        leaveAfterSave = false
        closer = nil
        armAutosave()
    }

    func requestClose(_ done: @escaping () -> Void) {
        closer = done
        let save = state.dirty && autoSave().isOn && !blocked && note != .gone
        guardLeave(.tab)
        if save { leaveSave() }
    }

    func saveThen(_ done: @escaping (Bool) -> Void) {
        guard state.dirty else {
            done(true)
            return
        }
        guard !blocked, !isConflict, note != .gone else {
            done(false)
            return
        }
        waiters.append(done)
        save()
    }
}
