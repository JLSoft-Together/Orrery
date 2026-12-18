use super::git::GitDiffSide;
use std::collections::HashMap;

pub type Counts = HashMap<String, (usize, usize)>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitNumstat {
    unstaged: Counts,
    staged: Counts,
}

pub const ARGS: [&str; 6] = ["diff", "--numstat", "-z", "-M", "--no-ext-diff", "--no-textconv"];

pub fn parse(raw: &str) -> Counts {
    let mut out = Counts::new();
    let mut fields = raw.split('\0');
    while let Some(rec) = fields.next() {
        let mut parts = rec.trim_start_matches('\n').splitn(3, '\t');
        let (Some(a), Some(r), Some(path)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let path = if path.is_empty() {
            fields.next();
            fields.next().unwrap_or("")
        } else {
            path
        };
        let (Ok(a), Ok(r)) = (a.parse(), r.parse()) else { continue };
        if !path.is_empty() {
            out.insert(path.to_owned(), (a, r));
        }
    }
    out
}

impl GitNumstat {
    pub fn from_raw(unstaged: &str, staged: &str) -> GitNumstat {
        GitNumstat { unstaged: parse(unstaged), staged: parse(staged) }
    }

    pub fn with(mut self, side: GitDiffSide, path: &str, added: usize, removed: usize) -> GitNumstat {
        self.side_mut(side).insert(path.to_owned(), (added, removed));
        self
    }

    fn side_mut(&mut self, side: GitDiffSide) -> &mut Counts {
        match side {
            GitDiffSide::Unstaged => &mut self.unstaged,
            GitDiffSide::Staged => &mut self.staged,
        }
    }

    pub fn get(&self, side: GitDiffSide, path: &str) -> Option<(usize, usize)> {
        match side {
            GitDiffSide::Unstaged => self.unstaged.get(path),
            GitDiffSide::Staged => self.staged.get(path),
        }
        .copied()
    }

    pub fn is_empty(&self) -> bool {
        self.unstaged.is_empty() && self.staged.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_plain_binary_and_renamed_records() {
        let raw = "3\t1\ta.rs\x00-\t-\timg.png\x005\t0\t\x00old.rs\x00new.rs\x002\t2\tdir/b c.rs\x00";
        let c = parse(raw);
        assert_eq!(c.get("a.rs"), Some(&(3, 1)));
        assert_eq!(c.get("new.rs"), Some(&(5, 0)));
        assert_eq!(c.get("dir/b c.rs"), Some(&(2, 2)));
        assert!(!c.contains_key("img.png"), "binary files carry no numbers");
        assert!(!c.contains_key("old.rs"));
        assert_eq!(c.len(), 3);
    }

    #[test]
    fn each_side_keeps_its_own_numbers() {
        let n = GitNumstat::from_raw("4\t1\tx.rs\0", "9\t0\tx.rs\0");
        assert_eq!(n.get(GitDiffSide::Unstaged, "x.rs"), Some((4, 1)));
        assert_eq!(n.get(GitDiffSide::Staged, "x.rs"), Some((9, 0)));
        assert_eq!(n.get(GitDiffSide::Staged, "y.rs"), None);
        assert!(GitNumstat::default().is_empty());
    }
}
