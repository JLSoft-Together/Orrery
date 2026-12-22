import Foundation
import OrreryBridge
import OrreryUI

extension ChangesModel {
    public func toggleStage(_ path: String) async {
        guard let f = files.first(where: { $0.path == path }) else { return }
        let paths = [f.path] + (f.oldPath.map { [$0] } ?? [])
        if f.stageState == .staged {
            await write { try await self.git.unstage(repo: self.repo, paths: paths) }
        } else {
            await write { try await self.git.stage(repo: self.repo, paths: paths) }
        }
    }

    public func stageAll() async {
        let paths = files.filter(\.unstaged).flatMap { [$0.path] + ($0.oldPath.map { [$0] } ?? []) }
        guard !paths.isEmpty else { return }
        await write { try await self.git.stage(repo: self.repo, paths: paths) }
    }

    public func unstageAll() async {
        let paths = files.filter(\.staged).flatMap { [$0.path] + ($0.oldPath.map { [$0] } ?? []) }
        guard !paths.isEmpty else { return }
        await write { try await self.git.unstage(repo: self.repo, paths: paths) }
    }

    public func hunkAction(_ hunk: Int, _ action: GitPatchAction) async {
        guard canApplyHunks, let text = patch.patch(hunk: hunk), let path = selected else { return }
        if action == .discard {
            confirm = .discardHunk(path: path, hunk: hunk, preview: patch.preview(hunk: hunk))
            return
        }
        await write { try await self.git.apply(repo: self.repo, patch: text, action: action) }
    }

    public func requestDiscard(_ path: String) {
        guard let f = files.first(where: { $0.path == path }), f.unstaged else { return }
        confirm = .discardFile(f)
    }

    public func requestSwitch(_ name: String) async {
        guard let b = branches.first(where: { $0.name == name }), !b.current else { return }
        if files.isEmpty {
            if await blockedByUnsaved(nil) { return }
            await write { try await self.git.switchBranch(repo: self.repo, name: name) }
        } else {
            confirm = .switchBranch(name)
        }
    }

    public func confirmPending() async {
        guard let pending = confirm else { return }
        confirm = nil
        if await blockedByUnsaved(Self.touched(pending)) { return }
        switch pending {
        case .discardFile(let f):
            await write { try await self.git.discard(repo: self.repo, change: f) }
        case .discardHunk(let path, let hunk, _):
            guard path == selected, let text = patch.patch(hunk: hunk) else { return }
            await write { try await self.git.apply(repo: self.repo, patch: text, action: .discard) }
        case .revertBlock(let path, let block, _):
            await applyRevert(path: path, block: block)
        case .switchBranch(let name):
            await write { try await self.git.switchBranch(repo: self.repo, name: name) }
        case .discardAll(let plan):
            await runDiscardAll(plan)
        }
    }

    public func unstagePath(_ path: String) async {
        await write { try await self.git.unstage(repo: self.repo, paths: [path]) }
    }

    public func cancelPending() {
        confirm = nil
    }

    public func commit() async {
        guard canCommit else { return }
        if let precommit, !(await precommit(repo, files.filter(\.staged).map(\.path))) { return }
        guard canCommit else { return }
        if amending {
            await commitAmend()
            return
        }
        let message = commitMessage
        if let summary = await write({ try await self.git.commit(repo: self.repo, message: message) }) {
            commitMessage = ""
            note = GitNote(text: L.f("git.commit.done", summary), error: false)
        }
    }

    @discardableResult
    func write<T>(_ op: () async throws -> T) async -> T? {
        guard !busy else { return nil }
        busy = true
        note = nil
        var result: T?
        do {
            result = try await op()
        } catch {
            note = GitNote(text: Self.message(error), error: true)
        }
        busy = false
        await load()
        return result
    }

    nonisolated static func message(_ error: any Error) -> String {
        switch error {
        case GitError.rejected(let s): return s
        case GitError.invalidName: return L.s("git.error.invalidName")
        case GitError.timedOut: return L.s("git.error.timedOut")
        default: return L.s(LoadFailure(error).messageKey)
        }
    }
}
