import Foundation
import OrreryBridge

public enum DraftCompare: Sendable, Equatable {
    case loading
    case same
    case ready(DraftDiff)
    case failed
}

public struct DraftOffer: Sendable, Equatable {
    public var row: DraftRow
    public var compare: DraftCompare?
    public var confirm = false
    public var failed = false
    public var busy = false
}

extension FilesModel {
    func forgetOffer() {
        offerToken += 1
        offer = nil
    }

    func lookForDraft() {
        forgetOffer()
        guard let center = desk?.drafts, let path = openPath else { return }
        let mine = offerToken
        Task {
            let rows = await center.list(["path": .string(path)])
            guard mine == offerToken, openPath == path else { return }
            guard let row = rows?.first(where: { center.queue.offerable($0.owner) }) else { return }
            offer = DraftOffer(row: row)
            center.markShown(path, [row.owner])
        }
    }

    private func currentOffer() -> (DraftCenter, DraftOffer)? {
        guard let center = desk?.drafts, let offer else { return nil }
        if center.queue.offerable(offer.row.owner) { return (center, offer) }
        lookForDraft()
        return nil
    }

    public func discardOffer() {
        guard let (center, now) = currentOffer() else { return }
        guard now.confirm else {
            offer?.confirm = true
            return
        }
        center.queue.claim(now.row.owner)
        center.queue.push(.drop(now.row.path, now.row.owner, now.row.seq))
        lookForDraft()
    }

    public func restoreOffer() async {
        guard let (center, now) = currentOffer(), !now.busy, let path = openPath else { return }
        offer?.busy = true
        offer?.failed = false
        let mine = offerToken
        let owner = now.row.owner
        let row = await center.list(["path": .string(path)])?.first { $0.owner == owner }
        let text = row == nil ? nil : await center.read(path, owner)
        guard mine == offerToken, openPath == path else { return }
        guard let row, let text else {
            offer?.busy = false
            offer?.failed = true
            return
        }
        if edit == nil { await startEdit() }
        while mine == offerToken, let edit, edit.path == path, edit.composing() {
            try? await Task.sleep(for: retryApply)
        }
        guard mine == offerToken, let edit, edit.path == path, edit.alive else {
            if mine == offerToken { offer?.busy = false }
            return
        }
        guard center.queue.offerable(owner) else {
            lookForDraft()
            return
        }
        forgetOffer()
        edit.restoreDraft(text, from: (path, owner, row.seq), changed: row.changed)
    }

    public func toggleCompare() {
        guard let center = desk?.drafts, let row = offer?.row else { return }
        if offer?.compare != nil {
            offer?.compare = nil
            return
        }
        offer?.compare = .loading
        let mine = offerToken
        let limit = compareDeadline
        Task {
            try? await Task.sleep(for: limit)
            guard mine == offerToken, offer?.compare == .loading else { return }
            offer?.compare = .failed
        }
        Task {
            let disk = DiskRead.parse(await center.queue.hub.call("ccm:read-file", [.string(row.path)]))
            let draft = await center.read(row.path, row.owner)
            var built = DraftCompare.failed
            if case .view(let view) = disk, view.kind == "text", let draft {
                let diff = await Task.detached(priority: .userInitiated) { FileRules.draftDiff(disk: view.text, draft: draft) }.value
                built = diff.identical ? .same : .ready(diff)
            }
            guard mine == offerToken, offer?.compare == .loading else { return }
            offer?.compare = built
        }
    }
}
