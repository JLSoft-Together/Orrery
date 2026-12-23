import Foundation
import OrreryBridge
import OrreryUI

extension CheckpointModel {
    private func diffRequest(_ path: String) -> (req: [String: JSONValue], live: Bool)? {
        var req: [String: JSONValue] = ["root": .string(root), "path": .string(path)]
        switch scope {
        case .turn:
            guard let pair else { return nil }
            req["from"] = .string(pair.before.id)
            req["to"] = .string(pair.after.id)
        case .since:
            guard let picked else { return nil }
            req["from"] = .string(picked)
            req["to"] = .string("worktree")
        }
        return (req, scope == .since)
    }

    public func openDiff(_ path: String) async {
        guard !closed, diffRequest(path) != nil else { return }
        note = nil
        await loadDiff(path)
    }

    private func loadDiff(_ path: String) async {
        guard let request = diffRequest(path) else { return }
        diffToken += 1
        let mine = diffToken
        diff = CheckpointFileDiff(path: path, live: request.live)
        let reply = CoreRepo.settled(await core.call("ccm:cp-file-diff", [.object(request.req)]))
        guard mine == diffToken, diff?.path == path else { return }
        diff?.loading = false
        switch reply {
        case .success(let v):
            if v["tooLarge"]?.bool == true {
                diff?.tooLarge = true
            } else {
                diff?.patch = DiffPatch.parse(v["text"]?.string ?? "")
                if request.live { diff?.hash = v["hash"]?.string }
            }
        case .failure(let e):
            diff?.failed = true
            note = GitNote(text: Self.errorText(e), error: true)
        }
    }

    public func closeDiff() {
        diffToken += 1
        diff = nil
    }

    func held(_ path: String) -> Bool {
        guard let unsaved, unsaved(root + "/" + path) else { return false }
        note = GitNote(text: L.s("git.m2.unsaved"), error: true)
        return true
    }

    public func revertHunk(_ index: Int) async {
        guard !busy, canRevert, let open = diff, let patch = open.patch.patch(hunk: index) else { return }
        note = nil
        if held(open.path) { return }
        busy = true
        var req: [String: JSONValue] = ["root": .string(root), "path": .string(open.path), "patch": .string(patch)]
        if open.live, let hash = open.hash { req["expectHash"] = .string(hash) }
        let mine = diffToken
        let reply = CoreRepo.settled(await core.call("ccm:cp-revert-hunk", [.object(req)]))
        busy = false
        switch reply {
        case .success:
            if mine == diffToken {
                if !open.live, diff?.patch == open.patch { diff?.patch.hunks.remove(at: index) }
                note = GitNote(text: L.s("git.m2b.cp.hunkReverted"), error: false)
            }
            await onChanged?()
            await reloadList()
            if open.live, mine == diffToken {
                await loadDiff(open.path)
                await refreshFiles()
            }
        case .failure(let e):
            if e.cancelled || mine != diffToken { return }
            switch e.code {
            case "changed":
                note = GitNote(text: L.s("git.m2b.cp.hunkChanged"), error: true)
                await loadDiff(open.path)
                await refreshFiles()
            case "stale":
                note = GitNote(text: L.s("git.m2b.cp.hunkStale"), error: true)
            default:
                note = GitNote(text: Self.errorText(e), error: true)
            }
        }
    }

    private func refreshFiles() async {
        guard !closed, scope == .since, let id = picked else { return }
        let mine = filesToken
        let reply = CoreRepo.settled(await core.call("ccm:cp-diff", [.object(["root": .string(root), "id": .string(id)])]))
        guard mine == filesToken, case .success(let v) = reply else { return }
        files = v["files"]?.array?.compactMap(CheckpointFile.parse) ?? []
    }
}
