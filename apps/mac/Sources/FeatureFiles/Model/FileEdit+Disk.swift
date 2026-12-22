import Foundation
import OrreryBridge

extension FileEdit {
    func checkDisk(forced: Bool = false) {
        runCheck(forced: forced, retry: true)
    }

    func recheckIfAsked() {
        guard checkAgain else { return }
        let forced = forcedAgain
        checkAgain = false
        forcedAgain = false
        checkDisk(forced: forced)
    }

    private func askAgain(forced: Bool) {
        checkAgain = true
        forcedAgain = forcedAgain || forced
    }

    private func runCheck(forced: Bool, retry: Bool) {
        guard alive else { return }
        if checking || state.saving {
            askAgain(forced: forced)
            return
        }
        checking = true
        let seen = writes
        Task {
            let next = DiskRead.parse(await hub.call("ccm:read-file", [.string(path)]))
            await checked(next, writes: seen, forced: forced, retry: retry)
        }
    }

    func checked(_ next: DiskRead, writes seen: Int, forced: Bool, retry: Bool) async {
        guard alive else { return }
        if state.saving {
            checking = false
            askAgain(forced: forced)
            return
        }
        guard writes == seen else {
            checking = false
            runCheck(forced: false, retry: retry)
            return
        }
        guard case .view(let view) = next else {
            if retry {
                try? await Task.sleep(for: retryDelay)
                checking = false
                runCheck(forced: forced, retry: false)
                return
            }
            checking = false
            unreadable(next)
            recheckIfAsked()
            return
        }
        checking = false
        if note == .gone { note = nil }
        if forced {
            note = .conflict(view.mtimeMs)
        } else {
            switch EditorRules.diskChange(view, known: mtime, dirty: state.dirty) {
            case .ignore: break
            case .conflict: note = .conflict(view.mtimeMs)
            case .reload: apply(view)
            }
        }
        publish()
        recheckIfAsked()
    }

    private func unreadable(_ next: DiskRead) {
        switch next {
        case .missing: note = .gone
        case .unreadable(let key): if state.dirty { note = .failed(key) }
        case .view: break
        }
        confirm = nil
        publish()
    }

    func apply(_ view: EditorDiskView) {
        cancelAutosave()
        if let key = EditGate.key(view) {
            note = .failed(key)
            blocked = true
            return
        }
        editor.reload(view.text)
        mtime = view.mtimeMs
        session.markClean()
        clearDraft()
        draft.base = view.text
        blocked = false
        note = nil
        confirm = nil
        leaveBlocked = false
        publish()
        scheduleFind()
    }

    public func askReload() {
        guard isConflict else { return }
        confirm = .reload
    }

    public func askKeep() {
        guard case .conflict(let m) = note else { return }
        confirm = .keep(m)
    }

    public func cancelConfirm() {
        confirm = nil
    }

    public func acceptConfirm() {
        let what = confirm
        confirm = nil
        switch what {
        case .reload: reloadNow()
        case .keep(let m):
            mtime = m
            note = nil
            leaveBlocked = false
            session.clearFailed()
            save()
        case nil: break
        }
    }

    private func reloadNow() {
        let asked = session.state.revision
        Task {
            let next = DiskRead.parse(await hub.call("ccm:read-file", [.string(path)]))
            guard alive, session.state.revision == asked, !state.saving else { return }
            if case .view(let view) = next { apply(view) } else { unreadable(next) }
        }
    }
}
