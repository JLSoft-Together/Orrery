import Foundation
import OrreryBridge

public enum AccessPhase: Sendable, Equatable {
    case idle, asking, refused
}

extension FilesModel {
    public var editDenied: Bool { editBlock == SaveOutcome.deniedKey }

    public func accessFolder(_ path: String) -> String {
        ((path as NSString).deletingLastPathComponent as NSString).lastPathComponent
    }

    private func requestAccess(_ path: String) async -> Bool {
        guard let desk, access != .asking else { return false }
        access = .asking
        let reply = await desk.hub.call("ccm:request-access", [.string(path)])
        let ok = (try? reply.get())?.bool == true
        access = ok ? .idle : .refused
        return ok
    }

    public func allowEdit() async {
        guard editDenied, let path = openPath else { return }
        let mine = editToken
        guard await requestAccess(path), mine == editToken, openPath == path else { return }
        editBlock = nil
        await startEdit()
    }

    public func allowSave() async {
        guard let edit, edit.note == .failed(SaveOutcome.deniedKey) else { return }
        guard await requestAccess(edit.path), edit.alive, self.edit === edit else { return }
        edit.accessGranted()
    }

    public func allowEntry() async {
        guard entry.denied else { return }
        let mine = entryToken
        let target: String
        switch (entry.op, entry.trash) {
        case (.new(let parent, _), _): target = parent
        case (.rename(let path, _), _): target = EntryRules.parent(path)
        case (_, let ask?): target = EntryRules.parent(ask.path)
        default: return
        }
        guard await requestAccess(target), mine == entryToken else { return }
        entry.error = nil
    }
}

extension FileEdit {
    func accessGranted() {
        note = nil
        session.clearFailed()
        publish()
        checkDisk()
    }
}
