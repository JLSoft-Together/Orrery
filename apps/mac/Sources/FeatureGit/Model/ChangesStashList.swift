import Foundation
import OrreryBridge
import OrreryUI

public struct StashEntry: Sendable, Equatable, Identifiable {
    public var hash: String
    public var index: Int
    public var message: String
    public var branch: String
    public var untracked: Bool
    public var id: String { hash }
    public var title: String { "stash@{\(index)}" + (message.isEmpty ? "" : ": " + message) }
}

public enum StashAction: String, Sendable, Equatable {
    case apply, pop, drop
}

public struct StashPanelState: Sendable, Equatable {
    public var items: [StashEntry] = []
    public var loading = true
    public var busy = false
    public var note: GitNote?
}

extension ChangesModel {
    public var hasStashPanel: Bool { core != nil }

    public func openStashes() async {
        guard core != nil, stashes == nil else { return }
        stashes = StashPanelState()
        await loadStashes()
    }

    public func closeStashes() {
        guard stashes?.busy != true else { return }
        stashSeq += 1
        stashes = nil
    }

    public func loadStashes() async {
        guard let core, stashes != nil else { return }
        stashSeq += 1
        let mine = stashSeq
        stashes?.loading = true
        let top = await git.root(repo: repo)
        let reply = CoreRepo.settled(await core.call("ccm:git-stash", [.object(["root": .string(top), "op": .string("list")])]))
        guard mine == stashSeq, stashes != nil else { return }
        stashes?.loading = false
        switch reply {
        case .success(let v):
            stashes?.items = v["stashes"]?.array?.compactMap { s in
                s["hash"]?.string.map {
                    StashEntry(hash: $0, index: Int(s["index"]?.number ?? 0), message: s["message"]?.string ?? "", branch: s["branch"]?.string ?? "", untracked: s["untracked"]?.bool ?? false)
                }
            } ?? []
        case .failure(let e):
            stashes?.note = GitNote(text: Self.stashError(e), error: true)
        }
    }

    public func runStash(_ action: StashAction, _ entry: StashEntry) async {
        guard let core, stashes?.busy == false, !busy else { return }
        stashes?.note = nil
        if action != .drop, await blockedByUnsaved(nil) {
            stashes?.note = note
            return
        }
        stashes?.busy = true
        busy = true
        let top = await git.root(repo: repo)
        let req: [String: JSONValue] = ["root": .string(top), "op": .string(action.rawValue), "hash": .string(entry.hash)]
        let reply = CoreRepo.settled(await core.call("ccm:git-stash", [.object(req)]))
        busy = false
        stashes?.busy = false
        switch reply {
        case .success:
            stashes?.note = GitNote(text: L.f("git.m2.stash.done.\(action.rawValue)", entry.title), error: false)
        case .failure(let e):
            if !e.cancelled { stashes?.note = GitNote(text: Self.stashError(e), error: true) }
        }
        await load()
        await loadStashes()
    }

    static func stashError(_ e: CoreOpError) -> String {
        let known = ["conflict", "dirty", "gone", "denied", "timeout", "unavailable"]
        let text = L.s("git.m2.stash.error." + (known.contains(e.code) ? e.code : "failed"))
        return [text, e.detail ?? ""].filter { !$0.isEmpty }.joined(separator: " ")
    }
}
