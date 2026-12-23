import Foundation
import OrreryBridge
import OrreryUI

extension FilesModel {
    public var isDirty: Bool { edit?.isDirty ?? false }
    public var canEdit: Bool { desk != nil && viewer == .text && edit == nil && !startingEdit }

    public func startEdit() async {
        guard canEdit, let desk, let path = openPath else { return }
        startingEdit = true
        editBlock = nil
        let mine = editToken
        let reply = await desk.hub.call("ccm:read-file", [.string(path)])
        guard mine == editToken else { return }
        startingEdit = false
        switch EditGate.open(reply) {
        case .failure(let refusal): editBlock = refusal.key
        case .success(let view): beginEdit(path, view, desk)
        }
    }

    private func beginEdit(_ path: String, _ view: EditorDiskView, _ desk: EditorDesk) {
        let inside = path.hasPrefix(root.hasSuffix("/") ? root : root + "/")
        let next = FileEdit(
            path: path, view: view, root: inside ? root : (path as NSString).deletingLastPathComponent,
            hub: desk.hub, autoSave: { [weak desk] in desk?.autoSave() ?? AutoSavePrefs() }
        )
        next.drafts = desk.drafts.queue
        next.draftTiming = desk.drafts.timing
        next.onState = { [weak desk] in desk?.report() }
        next.onProceed = { [weak self] to in self?.leftEdit(to) }
        edit = next
        query = ""
        next.editor.focus()
        next.checkDisk()
    }

    private func leftEdit(_ to: EditLeave) {
        let path = edit?.path
        dropEdit()
        switch to {
        case .open(let next): Task { await load(next) }
        case .close, .tab: if let path { Task { await load(path) } }
        }
    }

    func dropEdit() {
        editToken += 1
        startingEdit = false
        editBlock = nil
        guard edit != nil else { return }
        edit = nil
        desk?.report()
    }

    public func dismissEditBlock() { editBlock = nil }

    public func finishEdit() {
        edit?.guardLeave(.close)
    }

    public func requestClose(_ done: @escaping () -> Void) {
        guard let edit else {
            done()
            return
        }
        edit.requestClose(done)
    }

    public func close() {
        closed = true
        finder.cancel()
        forgetOffer()
        edit?.detach()
        dropEdit()
        watch?.want(nil)
    }

    func watchOpenFile() {
        guard !closed else { return }
        watch?.want(openPath.map { ($0 as NSString).deletingLastPathComponent })
    }

    func diskChanged(_ payload: JSONValue) {
        guard let path = edit?.path ?? openPath, EditArgs.touches(payload, path) else { return }
        if let edit { edit.checkDisk() } else { Task { await refresh() } }
    }
}
