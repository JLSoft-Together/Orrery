import Foundation

public struct SampleGitSource: GitSource {
    public init() {}

    public func status(repo: String) async throws -> [GitFileChange] {
        [
            GitFileChange(path: "src/rail/fold.rs", kind: .modified),
            GitFileChange(path: "src/rail/prefs.rs", kind: .modified, staged: true),
            GitFileChange(path: "src/rail/tree_cache.rs", kind: .untracked),
            GitFileChange(path: "docs/rail.md", oldPath: "docs/sidebar.md", kind: .renamed, staged: true),
        ]
    }

    public func diff(repo: String, change: GitFileChange) async throws -> String {
        """
        diff --git a/\(change.path) b/\(change.path)
        index 3f2a1c0..9b8e4d2 100644
        --- a/\(change.path)
        +++ b/\(change.path)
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

    public func worktrees(repo: String) async throws -> [GitWorktree] {
        [
            GitWorktree(path: "/Users/dev/work/orrery", branch: "feat/native-ui"),
            GitWorktree(path: "/Users/dev/work/orrery-wt/fix-palette-keys", branch: "fix/palette-keys"),
            GitWorktree(path: "/Users/dev/work/orrery/.claude/worktrees/release-notes", branch: "release-notes"),
        ]
    }
}
