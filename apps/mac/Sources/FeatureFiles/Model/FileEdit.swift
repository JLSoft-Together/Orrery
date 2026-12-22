import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class FileEdit {
    public internal(set) var path: String
    public let editor = CodeEditorModel()
    public internal(set) var state = EditorState()
    public internal(set) var note: EditNote?
    public internal(set) var confirm: EditConfirm?
    public internal(set) var leave: EditLeave?
    public internal(set) var leaveBlocked = false
    public internal(set) var hits: [NSRange] = []
    public internal(set) var hitCursor = 0
    public internal(set) var draftRefusal: DraftRefusal?
    @ObservationIgnored var draft = DraftState()
    @ObservationIgnored var drafts: DraftQueue?
    @ObservationIgnored var draftTiming = DraftTiming()

    @ObservationIgnored let session = EditorSession()
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored let root: String
    @ObservationIgnored let autoSave: () -> AutoSavePrefs
    @ObservationIgnored var onState: () -> Void = {}
    @ObservationIgnored var onProceed: (EditLeave) -> Void = { _ in }
    @ObservationIgnored var composing: () -> Bool = { false }
    @ObservationIgnored var retryDelay: Duration = .milliseconds(300)
    @ObservationIgnored var mtime: Double
    @ObservationIgnored var alive = true
    @ObservationIgnored var blocked = false
    @ObservationIgnored var checking = false
    @ObservationIgnored var checkAgain = false
    @ObservationIgnored var forcedAgain = false
    @ObservationIgnored var writes = 0
    @ObservationIgnored var leaveAfterSave = false
    @ObservationIgnored var retriedBusy = false
    @ObservationIgnored var closer: (() -> Void)?
    @ObservationIgnored var waiters: [(Bool) -> Void] = []
    @ObservationIgnored var pendingTrigger: AutoSaveTrigger?
    @ObservationIgnored var autosaveTask: Task<Void, Never>?
    @ObservationIgnored var findTask: Task<Void, Never>?
    @ObservationIgnored var query = ""

    init(path: String, view: EditorDiskView, root: String, hub: ChannelHub, autoSave: @escaping () -> AutoSavePrefs) {
        self.path = path
        self.root = root
        self.hub = hub
        self.autoSave = autoSave
        mtime = view.mtimeMs
        draft.base = view.text
        editor.setText(view.text, path: path)
        editor.onChange = { [weak self] in self?.edited() }
        editor.onSave = { [weak self] in self?.save() }
        editor.onBlur = { [weak self] in self?.autosave(.blur) }
        editor.onWindowResign = { [weak self] in self?.autosave(.window) }
        composing = { [weak editor] in editor?.isComposing ?? false }
    }

    public var name: String { (path as NSString).lastPathComponent }
    public var isDirty: Bool { state.dirty }

    public var isConflict: Bool {
        if case .conflict = note { return true }
        return false
    }

    public var canSave: Bool {
        if note == .gone { return !state.saving }
        return state.dirty && !state.saving && !isConflict
    }

    func publish() {
        let next = session.state
        if next != state { state = next }
        onState()
    }

    func edited() {
        guard alive else { return }
        session.edit()
        if !blocked, case .failed = note { note = nil }
        armAutosave()
        publish()
        scheduleFind()
        armDraft()
    }

    public func save(auto: Bool = false) {
        guard alive, !isConflict else { return }
        if note == .gone {
            recreate()
            return
        }
        cancelAutosave()
        pendingTrigger = nil
        guard let rev = session.beginSave() else { return }
        publish()
        let text = editor.text
        draft.sent = text
        write(rev, EditArgs.save(path, text, mtime: mtime, auto: auto))
    }

    private func write(_ rev: UInt64, _ args: [JSONValue]) {
        Task {
            let reply = await hub.call("ccm:file-write", args)
            saved(rev, SaveOutcome.parse(reply))
        }
    }

    private func recreate() {
        guard !state.saving else { return }
        cancelAutosave()
        if !session.state.dirty { session.edit() }
        guard let rev = session.beginSave() else { return }
        publish()
        Task {
            let reply = await hub.call("ccm:create-entry", EditArgs.create(root: root, path: path))
            guard alive else { return }
            let v = try? reply.get()
            guard v?["ok"]?.bool == true else {
                let exists = v?["error"]?.string == "exists"
                saved(rev, exists ? .conflict : .failed(SaveOutcome.failedKey))
                return
            }
            note = nil
            let text = editor.text
            draft.sent = text
            write(rev, EditArgs.save(path, text, mtime: nil, auto: false))
        }
    }

    func saved(_ rev: UInt64, _ outcome: SaveOutcome) {
        guard alive else { return }
        switch outcome {
        case .saved(let m):
            session.finishSave(rev, ok: true)
            mtime = m
            writes += 1
            note = nil
            confirm = nil
            leaveBlocked = false
            blocked = false
            retriedBusy = false
            publish()
            savedDraft()
            afterSaved()
        case .conflict:
            session.finishSave(rev, ok: false)
            leaveAfterSave = false
            publish()
            settleWaiters(false)
            checkDisk(forced: true)
        case .failed(let key):
            session.finishSave(rev, ok: false)
            leaveAfterSave = false
            note = .failed(key)
            publish()
            settleWaiters(false)
            if key == SaveOutcome.missingKey { checkAgain = true }
            recheckIfAsked()
        }
    }

    private func afterSaved() {
        if state.dirty {
            if !waiters.isEmpty || (leaveAfterSave && leave != nil) {
                save()
                return
            }
        } else {
            if leaveAfterSave, let to = leave {
                leaveAfterSave = false
                proceed(to)
                return
            }
            settleWaiters(true)
        }
        armAutosave()
        recheckIfAsked()
    }

    func settleWaiters(_ ok: Bool) {
        let all = waiters
        waiters = []
        for w in all { w(ok) }
    }

    func detach() {
        alive = false
        cancelAutosave()
        stopDraft()
        findTask?.cancel()
        editor.onChange = {}
        editor.onSave = {}
        editor.onBlur = {}
        editor.onWindowResign = {}
        settleWaiters(true)
    }
}
