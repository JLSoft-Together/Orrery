import Foundation
import OrreryBridge
import OrreryUI

struct DraftState {
    var owner = DraftQueue.newOwner()
    var base: String?
    var sent: String?
    var written: String?
    var replaces: (path: String, owner: String, seq: UInt64)?
    var idle: Task<Void, Never>?
    var cap: Task<Void, Never>?
}

struct DraftTiming: Sendable {
    var idle: Duration = .seconds(2)
    var cap: Duration = .seconds(10)
}

extension FileEdit {
    static let draftMaxBytes = 2 * 1024 * 1024

    private static func plain(_ s: String) -> String {
        String(s.drop { $0 == "\u{feff}" }).replacingOccurrences(of: "\r\n", with: "\n").replacingOccurrences(of: "\r", with: "")
    }

    private func stopDraftTimers() {
        draft.idle?.cancel()
        draft.cap?.cancel()
        draft.idle = nil
        draft.cap = nil
    }

    private func draftTimer(_ after: Duration) -> Task<Void, Never> {
        Task { [weak self] in
            try? await Task.sleep(for: after)
            guard !Task.isCancelled else { return }
            self?.flushDraft()
        }
    }

    func armDraft() {
        guard alive, drafts != nil else { return }
        if draft.replaces != nil, session.state.dirty, !composing() {
            flushDraft()
            return
        }
        draft.idle?.cancel()
        draft.idle = draftTimer(draftTiming.idle)
        if draft.cap == nil { draft.cap = draftTimer(draftTiming.cap) }
    }

    func flushDraft() {
        stopDraftTimers()
        guard alive, let drafts else { return }
        if session.state.dirty, composing() {
            armDraft()
            return
        }
        for job in draftJobs(exit: false) { drafts.push(job) }
    }

    func keepDraft(_ done: @escaping (Bool) -> Void) {
        stopDraftTimers()
        guard let drafts, session.state.dirty else {
            done(!session.state.dirty)
            return
        }
        let jobs = draftJobs(exit: true)
        if let write = jobs.first(where: { $0.channel == DraftJob.write }) {
            write.done.append(done)
        } else {
            done(draftRefusal == nil)
        }
        for job in jobs { drafts.push(job) }
    }

    private func draftJobs(exit: Bool) -> [DraftJob] {
        guard let drafts else { return [] }
        var text = session.state.dirty ? editor.text : nil
        if let t = text, let base = draft.base, Self.plain(base) == Self.plain(t) { text = nil }
        var refusal: DraftRefusal?
        if let t = text {
            if FileRules.isSecret(path) { refusal = .secret } else if t.utf8.count > Self.draftMaxBytes { refusal = .tooLarge }
        }
        setRefusal(refusal)
        if refusal == .tooLarge { return [] }
        guard let text, refusal == nil else {
            var out: [DraftJob] = []
            if let written = draft.written {
                draft.written = nil
                out.append(drafts.deleteJob(written, draft.owner))
            }
            if refusal == nil, let old = draft.replaces {
                draft.replaces = nil
                out.append(.drop(old.path, old.owner, old.seq))
            }
            return out
        }
        let moved = draft.written.flatMap { $0 != path ? $0 : nil }
        draft.written = path
        let job = drafts.writeJob(draft.owner, [
            "path": .string(path), "root": .string(root), "text": .string(text), "baseMtime": .number(mtime), "exit": .bool(exit),
        ])
        if let old = draft.replaces {
            draft.replaces = nil
            job.then = .drop(old.path, old.owner, old.seq)
        } else if let moved {
            job.then = .drop(moved, draft.owner, DraftQueue.movedSeq)
        }
        let owner = draft.owner
        job.refused = { [weak self] why in
            guard let self, self.draft.owner == owner else { return }
            self.setRefusal(why)
        }
        return [job]
    }

    private func setRefusal(_ next: DraftRefusal?) {
        if draftRefusal != next { draftRefusal = next }
    }

    func clearDraft() {
        stopDraftTimers()
        setRefusal(nil)
        guard let drafts else { return }
        if let written = draft.written {
            draft.written = nil
            drafts.push(drafts.deleteJob(written, draft.owner))
        }
        if let old = draft.replaces {
            draft.replaces = nil
            drafts.push(.drop(old.path, old.owner, old.seq))
        }
    }

    func savedDraft() {
        draft.base = draft.sent
        draft.sent = nil
        if session.state.dirty { armDraft() } else { clearDraft() }
    }

    func restoreDraft(_ text: String, from old: (path: String, owner: String, seq: UInt64), changed: Bool) {
        guard let drafts else { return }
        flushDraft()
        drafts.claim(old.owner)
        stopDraftTimers()
        draft.owner = DraftQueue.newOwner()
        draft.written = nil
        draft.replaces = old
        if changed { note = .conflict(mtime) }
        editor.replaceAll(text)
    }

    func stopDraft() { stopDraftTimers() }
}
