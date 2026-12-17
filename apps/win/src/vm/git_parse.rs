use super::git::{GitBranch, GitChangeKind, GitFileChange, GitWorktree};

fn kind(x: char, y: char) -> GitChangeKind {
    if x == '?' && y == '?' {
        return GitChangeKind::Untracked;
    }
    if x == 'U' || y == 'U' || (x == 'A' && y == 'A') || (x == 'D' && y == 'D') {
        return GitChangeKind::Conflicted;
    }
    if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') {
        return GitChangeKind::Renamed;
    }
    if x == 'D' || y == 'D' {
        return GitChangeKind::Deleted;
    }
    if x == 'A' || y == 'A' {
        return GitChangeKind::Added;
    }
    if x == 'T' || y == 'T' {
        return GitChangeKind::TypeChanged;
    }
    GitChangeKind::Modified
}

pub fn parse_status(raw: &str) -> Vec<GitFileChange> {
    let mut fields = raw.split('\0').filter(|f| !f.is_empty());
    let mut out = Vec::new();
    while let Some(entry) = fields.next() {
        let mut chars = entry.chars();
        let (Some(x), Some(y), Some(' ')) = (chars.next(), chars.next(), chars.next()) else { continue };
        let path: String = chars.collect();
        if path.is_empty() {
            continue;
        }
        let renamed = matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C');
        let old_path = if renamed { fields.next().map(str::to_owned) } else { None };
        let untracked = x == '?';
        out.push(GitFileChange { path, old_path, kind: kind(x, y), staged: x != ' ' && !untracked, unstaged: y != ' ' || untracked });
    }
    out
}

pub fn parse_worktrees(raw: &str) -> Vec<GitWorktree> {
    let mut out = Vec::new();
    let mut cur: Option<GitWorktree> = None;
    for line in raw.lines() {
        if line.is_empty() {
            out.extend(cur.take());
        } else if let Some(p) = line.strip_prefix("worktree ") {
            out.extend(cur.take());
            cur = Some(GitWorktree { path: p.to_owned(), ..Default::default() });
        } else if let (Some(c), Some(r)) = (cur.as_mut(), line.strip_prefix("branch ")) {
            c.branch = Some(r.strip_prefix("refs/heads/").unwrap_or(r).to_owned());
        } else if let (Some(c), "bare") = (cur.as_mut(), line) {
            c.bare = true;
        } else if let (Some(c), "detached") = (cur.as_mut(), line) {
            c.detached = true;
        }
    }
    out.extend(cur);
    out
}

pub fn parse_branches(raw: &str) -> Vec<GitBranch> {
    raw.lines()
        .filter_map(|l| {
            let (head, name) = l.split_once('\0')?;
            (!name.is_empty()).then(|| GitBranch { name: name.to_owned(), current: head.trim() == "*" })
        })
        .collect()
}

pub fn commit_summary(out: &str) -> String {
    let line = out.lines().find(|l| l.starts_with('[')).unwrap_or_default();
    let Some((head, subject)) = line.split_once("] ") else { return line.trim().to_owned() };
    let hash = head.rsplit(' ').next().unwrap_or_default();
    format!("{hash} {subject}").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_porcelain_z() {
        let raw = " M src/a.rs\0A  new.rs\0R  b.rs\0old_b.rs\0?? notes.md\0UU c.rs\0 D gone.rs\0MM both.rs\0";
        let v = parse_status(raw);
        assert_eq!(v.len(), 7);
        assert_eq!((v[0].kind, v[0].staged, v[0].unstaged), (GitChangeKind::Modified, false, true));
        assert_eq!((v[1].kind, v[1].staged, v[1].unstaged), (GitChangeKind::Added, true, false));
        assert_eq!((v[2].kind, v[2].old_path.as_deref()), (GitChangeKind::Renamed, Some("old_b.rs")));
        assert_eq!((v[3].kind, v[3].staged, v[3].unstaged), (GitChangeKind::Untracked, false, true));
        assert_eq!(v[4].kind, GitChangeKind::Conflicted);
        assert_eq!(v[5].kind, GitChangeKind::Deleted);
        assert!(v[6].staged && v[6].unstaged);
        assert!(parse_status("").is_empty());
    }

    #[test]
    fn worktree_porcelain() {
        let raw =
            "worktree /r/app\nHEAD abc\nbranch refs/heads/main\n\nworktree /r/app-wt/feat\nHEAD def\nbranch refs/heads/feat/x\n\nworktree /r/app-wt/tmp\nHEAD 123\ndetached\n";
        let v = parse_worktrees(raw);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].branch.as_deref(), Some("main"));
        assert_eq!(v[1].path, "/r/app-wt/feat");
        assert_eq!(v[1].branch.as_deref(), Some("feat/x"));
        assert!(v[2].detached && v[2].branch.is_none());
    }

    #[test]
    fn branches_and_commit_summary() {
        let b = parse_branches("*\0master\n \0feat/x\nbad\n");
        assert_eq!(b, [GitBranch { name: "master".into(), current: true }, GitBranch { name: "feat/x".into(), current: false }]);
        assert_eq!(commit_summary("[master 1a2b3c4] Fix rail\n 1 file changed\n"), "1a2b3c4 Fix rail");
        assert_eq!(commit_summary("[main (root-commit) abcdef0] init\n"), "abcdef0 init");
    }
}
