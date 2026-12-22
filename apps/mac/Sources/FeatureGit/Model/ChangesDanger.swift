import Foundation
import OrreryBridge
import OrreryUI

public struct DiscardAllPlan: Sendable, Equatable {
    public var changes: [GitFileChange]
    public var staged: Bool
    public var stamps: [String]

    public static let listed = 8

    public static func targets(_ files: [GitFileChange], staged: Bool) -> [GitFileChange] {
        files.filter { (staged ? $0.staged : $0.unstaged) && $0.kind != .conflicted && !$0.path.hasSuffix("/") }
    }

    public func trashes(_ f: GitFileChange) -> Bool {
        if staged { return !f.unstaged && f.kind != .deleted }
        return f.kind == .untracked
    }

    public var trashed: Int { changes.filter(trashes).count }

    public var preview: [String] {
        let shown = changes.prefix(Self.listed).map { $0.kind.letter + " " + $0.path }
        return changes.count > Self.listed ? shown + ["+" + String(changes.count - Self.listed)] : shown
    }
}

extension ChangesModel {
    public var amending: Bool { canAmend && amendHead != nil }

    public func canDiscardAll(staged: Bool) -> Bool { !busy && !DiscardAllPlan.targets(files, staged: staged).isEmpty }

    public var conflictedSelection: GitFileChange? { selectedChange.flatMap { $0.kind == .conflicted ? $0 : nil } }

    static func touched(_ pending: GitConfirm) -> [String]? {
        switch pending {
        case .discardFile(let f): [f.path]
        case .discardHunk(let path, _, _), .revertBlock(let path, _, _): [path]
        case .switchBranch: nil
        case .discardAll(let plan): plan.changes.flatMap { [$0.path] + ($0.oldPath.map { [$0] } ?? []) }
        }
    }

    func blockedByUnsaved(_ paths: [String]?) async -> Bool {
        guard let unsaved else { return false }
        let top = await git.root(repo: repo)
        let targets = paths.map { $0.map { top + "/" + $0 } } ?? [top]
        guard targets.contains(where: unsaved) else { return false }
        note = GitNote(text: L.s("git.m2.unsaved"), error: true)
        return true
    }

    public func requestDiscardAll(staged: Bool) async {
        guard canDiscardAll(staged: staged), confirm == nil else { return }
        let targets = DiscardAllPlan.targets(files, staged: staged)
        var stamps: [String] = []
        for change in targets { stamps.append(await git.stamp(repo: repo, change: change)) }
        guard confirm == nil else { return }
        confirm = .discardAll(DiscardAllPlan(changes: targets, staged: staged, stamps: stamps))
    }

    func runDiscardAll(_ plan: DiscardAllPlan) async {
        await write {
            var first: (any Error)?
            for (change, seen) in zip(plan.changes, plan.stamps) {
                do {
                    try await self.git.discardGroup(repo: self.repo, change: change, staged: plan.staged, seen: seen)
                } catch {
                    first = first ?? error
                }
            }
            if let first { throw first }
        }
    }

    public func markResolved(_ path: String) async {
        if await blockedByUnsaved([path]) { return }
        await write { try await self.git.markResolved(repo: self.repo, path: path) }
    }

    func refreshAmend(_ gen: Int) async {
        guard let core else { return }
        if !coreReady { coreReady = await core.register() }
        let top = await git.root(repo: repo)
        let can = await core.channels.call("ccm:git-can-amend", [.string(top)])
        let merge = await core.channels.call("ccm:git-merge-state", [.string(top)])
        let head = await git.head(repo: repo)
        guard loadGen == gen else { return }
        var next = false
        if case .success(.bool(true)) = can { next = true }
        if case .success(let v) = merge, v["kind"]?.string != nil { next = false }
        canAmend = next
        if let seen = amendHead, seen != head || !next {
            dropAmend()
            note = GitNote(text: L.s("git.m2.amend.moved"), error: true)
        }
    }

    public func setAmend(_ on: Bool) async {
        amendToken += 1
        let mine = amendToken
        guard on else {
            dropAmend()
            return
        }
        guard canAmend, !busy else { return }
        let head = await git.head(repo: repo)
        let message = await git.headMessage(repo: repo)
        guard mine == amendToken, !head.isEmpty else { return }
        amendHead = head
        if commitMessage.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, !message.isEmpty {
            commitMessage = message
            amendText = message
        }
    }

    func dropAmend() {
        amendHead = nil
        if let amendText, commitMessage == amendText { commitMessage = "" }
        amendText = nil
    }

    func commitAmend() async {
        guard let core, let seen = amendHead, !busy else { return }
        busy = true
        note = nil
        let message = commitMessage
        let top = await git.root(repo: repo)
        if await git.head(repo: repo) != seen {
            note = GitNote(text: L.s("git.m2.amend.moved"), error: true)
        } else {
            let req: [String: JSONValue] = ["root": .string(top), "message": .string(message), "amend": .bool(true), "scan": .bool(false)]
            switch CoreRepo.settled(await core.call("ccm:git-commit", [.object(req)])) {
            case .success(let v):
                commitMessage = ""
                amendText = nil
                note = GitNote(text: L.f("git.commit.done", v["subject"]?.string ?? ""), error: false)
            case .failure(let e):
                if !e.cancelled { note = GitNote(text: Self.amendError(e), error: true) }
            }
        }
        amendHead = nil
        busy = false
        await load()
    }

    static func amendError(_ e: CoreOpError) -> String {
        if e.code == "pushed" { return L.s("git.m2.amend.pushed") }
        return [L.s("git.m2.amend.failed"), e.detail ?? ""].filter { !$0.isEmpty }.joined(separator: " ")
    }
}
