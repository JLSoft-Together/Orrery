import Foundation

public struct SampleGitSource: GitSource {
    let state = SampleGitState()

    public init() {}

    public func status(repo: String) async throws -> [GitFileChange] {
        state.files()
    }

    public func numstat(repo: String) async throws -> [String: GitNumstat] {
        ["src/rail/fold.rs": GitNumstat(added: 9, removed: 3), "src/rail/prefs.rs": GitNumstat(added: 14, removed: 0), "docs/rail.md": GitNumstat(added: 2, removed: 2)]
    }

    public func diff(repo: String, change: GitFileChange) async throws -> String {
        Self.sampleDiff(change.path)
    }

    public func diff(repo: String, change: GitFileChange, side: GitDiffSide) async throws -> String {
        let f = state.files().first { $0.path == change.path } ?? change
        return (side == .staged ? f.staged : f.unstaged) ? Self.sampleDiff(change.path) : ""
    }

    public func worktrees(repo: String) async throws -> [GitWorktree] {
        [
            GitWorktree(path: "/Users/dev/work/orrery", branch: "feat/native-ui"),
            GitWorktree(path: "/Users/dev/work/orrery-wt/fix-palette-keys", branch: "fix/palette-keys"),
            GitWorktree(path: "/Users/dev/work/orrery/.claude/worktrees/release-notes", branch: "release-notes"),
        ]
    }

    public func branches(repo: String) async throws -> [GitBranch] { state.branchList() }
    public func stage(repo: String, paths: [String]) async throws { state.set(paths, staged: true) }
    public func unstage(repo: String, paths: [String]) async throws { state.set(paths, staged: false) }
    public func apply(repo: String, patch: String, action: GitPatchAction) async throws {}
    public func discard(repo: String, change: GitFileChange) async throws { state.remove(change.path) }
    public func commit(repo: String, message: String) async throws -> String { state.commit(message) }
    public func switchBranch(repo: String, name: String) async throws { state.switchTo(name) }
    public func stash(repo: String, name: String, includeUntracked: Bool) async throws {
        guard state.stashAll(includeUntracked: includeUntracked) else { throw GitError.rejected("nothing") }
    }
    public func addWorktree(repo: String, path: String, branch: String) async throws {
        guard GitRefName.isValid(branch) else { throw GitError.invalidName }
    }

    static func sampleDiff(_ path: String) -> String {
        """
        diff --git a/\(path) b/\(path)
        index 3f2a1c0..9b8e4d2 100644
        --- a/\(path)
        +++ b/\(path)
        @@ -12,9 +12,14 @@ pub struct FoldState {
             collapsed: HashSet<String>,
             version: u32,
         }
        -
        -impl FoldState {
        -    pub fn toggle(&mut self, id: &str) {
        +
        +impl FoldState {
        +    pub fn toggle(&mut self, id: &str) -> bool {
        +        let key = fold_key(id);
        +        if !self.collapsed.remove(&key) {
        +            self.collapsed.insert(key);
        +        }
        +        self.version += 1;
        +        self.collapsed.contains(id)
             }
         }
        \\ No newline at end of file
        """
    }
}

final class SampleGitState: @unchecked Sendable {
    private let lock = NSLock()
    private var list: [GitFileChange] = [
        GitFileChange(path: "src/rail/fold.rs", kind: .modified),
        GitFileChange(path: "src/rail/prefs.rs", kind: .modified, staged: true),
        GitFileChange(path: "src/rail/tree_cache.rs", kind: .untracked),
        GitFileChange(path: "docs/rail.md", oldPath: "docs/sidebar.md", kind: .renamed, staged: true),
    ]
    private var current = "feat/native-ui"
    private let names = ["feat/native-ui", "master", "fix/palette-keys"]

    func files() -> [GitFileChange] { lock.withLock { list } }

    func set(_ paths: [String], staged: Bool) {
        lock.withLock {
            for i in list.indices where paths.contains(list[i].path) {
                list[i].staged = staged
                list[i].unstaged = !staged
            }
        }
    }

    func stashAll(includeUntracked: Bool) -> Bool {
        lock.withLock {
            let before = list.count
            list.removeAll { includeUntracked || $0.kind != .untracked }
            return list.count < before
        }
    }

    func remove(_ path: String) {
        lock.withLock { list.removeAll { $0.path == path && !$0.staged } }
    }

    func commit(_ message: String) -> String {
        lock.withLock {
            list.removeAll { $0.staged && !$0.unstaged }
            for i in list.indices { list[i].staged = false }
        }
        return "a1b2c3d " + (message.split(separator: "\n").first.map(String.init) ?? "")
    }

    func branchList() -> [GitBranch] {
        lock.withLock { names.map { GitBranch(name: $0, current: $0 == current) } }
    }

    func switchTo(_ name: String) {
        lock.withLock { if names.contains(name) { current = name } }
    }
}
