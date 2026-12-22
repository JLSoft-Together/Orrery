import Foundation
import OrreryBridge
import OrreryUI

extension WorktreeModel {
    public func editScript(_ row: WorktreeRow) {
        scriptDraft = checklists[row.path]?.script ?? ""
        scriptEditing = row.path
    }

    public func cancelScript() {
        scriptEditing = nil
        scriptDraft = ""
    }

    public func saveScript(_ row: WorktreeRow) async {
        let script = scriptDraft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard await edit(row, ["op": .string("setScript"), "script": .string(script)]) else { return }
        if scriptEditing == row.path { cancelScript() }
    }

    public func runScript(_ row: WorktreeRow) async {
        guard let openCheck = runCheck, !checking.contains(row.path), let shown = checklists[row.path]?.script, WorktreeScript.runnable([shown]) else { return }
        let mine = seq
        checking.insert(row.path)
        note = nil
        let reply = await checklist(row, ["op": .string("list")])
        guard mine == seq, open else {
            checking.remove(row.path)
            return
        }
        guard case .success(let v) = reply else {
            checking.remove(row.path)
            if case .failure(let e) = reply { note = GitNote(text: errorText(e), error: true) }
            return
        }
        let fresh = WorktreeChecklist.parse(v)
        checklists[row.path] = fresh
        guard fresh.script == shown, !fresh.head.isEmpty else {
            checking.remove(row.path)
            note = GitNote(text: L.s("n2.wt.check.changed"), error: true)
            return
        }
        _ = await edit(row, ["op": .string("setCheck"), "state": .string("running"), "head": .string(fresh.head)])
        let channels = self.channels
        let report: @MainActor (Int32?) -> Void = { [weak self] code in
            let state = code.map { $0 == 0 ? "pass" : "fail" } ?? "idle"
            let req: [String: JSONValue] = ["dir": .string(row.root), "wt": .string(row.path), "op": .string("setCheck"), "state": .string(state), "head": .string(fresh.head)]
            Task { @MainActor in
                let reply = CoreRepo.settled(await CoreRepo(channels: channels, cwd: row.root).call("ccm:checklist", [.object(req)], ask: false))
                guard let self else { return }
                self.checking.remove(row.path)
                if case .success(let v) = reply, self.repo == self.checkRepo(row) { self.checklists[row.path] = WorktreeChecklist.parse(v) }
            }
        }
        checkRepos[row.path] = repo
        guard mine == seq, open else { return report(nil) }
        close()
        openCheck(row.path, L.f("n2.wt.check.tab", row.name), shown, report)
    }

    private func checkRepo(_ row: WorktreeRow) -> String? { checkRepos[row.path] }
}
