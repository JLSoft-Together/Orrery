import Foundation
import OrreryBridge
import OrreryUI

extension WorktreeModel {
    func blockedByUnsaved(_ paths: [String]) -> Bool {
        guard let unsaved, paths.contains(where: unsaved) else { return false }
        note = GitNote(text: L.s("git.m2.unsaved"), error: true)
        return true
    }

    private func settle(_ next: GitNote?, _ mine: Int) async {
        guard mine == seq else { return }
        busy = nil
        note = next
        onChanged()
        await scan(ask: false)
    }

    public func merge(_ row: WorktreeRow, mode: WorktreeMergeMode) async {
        guard busy == nil, canMerge(row), let branch = row.branch, !blockedByUnsaved([row.root]) else { return }
        let mine = seq
        busy = .merge(row.path)
        await flushRemovals()
        note = nil
        let reply = await request("ccm:wt-merge", ["dir": .string(row.root), "branch": .string(branch), "mode": .string(mode.rawValue), "keep": .bool(false)])
        switch reply {
        case .success(let v):
            await settle(GitNote(text: L.f("m3.wt.merged", branch, String((v["hash"]?.string ?? "").prefix(8))), error: false), mine)
        case .failure(let e):
            await settle(e.cancelled ? nil : GitNote(text: errorText(e), error: true), mine)
        }
    }

    public func remove(_ row: WorktreeRow) async {
        guard busy == nil, cleanupOffer == nil, canRemove(row), !blockedByUnsaved([row.path]) else { return }
        await prepareRemoval([row], sweep: false, kind: .remove(row.path))
    }

    public func sweep() async {
        guard busy == nil, cleanupOffer == nil, !removable.isEmpty, !blockedByUnsaved(removable.map(\.path)) else { return }
        await prepareRemoval(removable, sweep: true, kind: .sweep)
    }

    func removePaths(_ paths: [String], as kind: WorktreeBusy, cleaned: Bool = false, before: GitNote? = nil) async {
        guard !blockedByUnsaved(paths) else { return }
        let mine = seq
        busy = kind
        note = nil
        var req = activity()
        req["op"] = .string("remove")
        req["paths"] = .array(paths.map { .string($0) })
        let reply = await request("ccm:wt-sweep", req)
        switch reply {
        case .success(let v):
            await settle(Self.joined([before, Self.removalNote(v)]), mine)
        case .failure(let e):
            let kept = cleaned ? GitNote(text: L.f("m12.wt.cleanup.kept", paths.joined(separator: ", ")), error: true) : nil
            await settle(Self.joined([before, kept, e.cancelled ? nil : GitNote(text: errorText(e), error: true)]), mine)
        }
    }

    static func joined(_ notes: [GitNote?]) -> GitNote? {
        let all = notes.compactMap { $0 }
        return all.isEmpty ? nil : GitNote(text: all.map(\.text).joined(separator: " "), error: all.contains(where: \.error))
    }

    static func removalNote(_ v: JSONValue) -> GitNote? {
        let results = v["results"]?.array ?? []
        let removed = results.filter { $0["removed"]?.bool == true }.count
        let failed = results.filter { $0["removed"]?.bool != true }.compactMap { $0["error"]?.string }
        let skipped = (v["skipped"]?.array ?? []).flatMap { $0["reasons"]?.array?.compactMap(\.string) ?? [] }
        let why = (skipped + failed).map { L.s(WorktreeText.reasonKey($0)) }.joined(separator: ", ")
        var parts: [String] = []
        if removed > 0 { parts.append(L.f("m3.wt.removed", removed)) }
        let kept = results.filter { $0["branch"]?.string == "kept" }.count
        if kept > 0 { parts.append(L.f("m3.wt.branchKept", kept)) }
        if !why.isEmpty { parts.append(L.f("m3.wt.skipped", why)) }
        return parts.isEmpty ? nil : GitNote(text: parts.joined(separator: " "), error: removed == 0)
    }

    public func create() async {
        guard canCreate, let path = newPath else { return }
        let branch = branchName.trimmingCharacters(in: .whitespacesAndNewlines)
        let mine = seq
        busy = .create
        note = nil
        do {
            try await git.addWorktree(repo: repo, path: path, branch: branch)
            guard mine == seq else { return }
            branchName = ""
            let setup = await offerSetup(branch: branch, path: path, mine: mine)
            await settle(Self.joined([GitNote(text: L.f("m3.wt.new.done", branch), error: false), setup]), mine)
        } catch {
            let detail = (error as? GitError)?.detail?.split(separator: "\n").first.map(String.init)
            await settle(GitNote(text: errorText(CoreOpError((error as? GitError) == .invalidName ? "invalid-name" : "git", detail)), error: true), mine)
        }
    }
}
