use super::machines::SessionRef;
use core_vm::diff::Side;
use serde::{Deserialize, Serialize};

pub const PROMPT_MAX: usize = 6000;
pub const SNIPPET_LINES: usize = 4;
pub const SNIPPET_COLS: usize = 200;
pub const COMMENTS_MAX: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffComment {
    pub id: u64,
    pub path: String,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
    pub snippet: Vec<String>,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    #[serde(skip)]
    pub stale: bool,
}

impl DiffComment {
    pub fn location(&self) -> String {
        match (self.start_line, self.end_line) {
            (Some(a), Some(b)) if b != a => format!("{}:{a}-{b}", self.path),
            (Some(a), _) => format!("{}:{a}", self.path),
            _ => self.path.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommentTarget {
    pub session: SessionRef,
    pub title: String,
}

fn cut(s: &str) -> String {
    s.chars().take(SNIPPET_COLS).collect()
}

pub fn snippet<'a>(lines: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    lines.into_iter().take(SNIPPET_LINES).map(cut).collect()
}

const OLD_SIDE: &str = " (old side of the diff: line numbers are from the previous version, HEAD or the staged copy, not the current file)";

pub fn build_prompt(comments: &[DiffComment], repo_name: &str) -> (String, usize) {
    let mut text = format!("Review notes on my uncommitted changes in {repo_name}. Please address each one:\n");
    let mut included = 0;
    for (i, c) in comments.iter().enumerate() {
        let old = if c.side == Some(Side::Left) { OLD_SIDE } else { "" };
        let mut block = format!("\n{}. {}{old}\n", i + 1, c.location());
        for s in &c.snippet {
            block.push_str(&format!("   > {s}\n"));
        }
        block.push_str(&format!("   {}\n", c.text.replace('\n', "\n   ")));
        if text.chars().count() + block.chars().count() > PROMPT_MAX - 80 {
            break;
        }
        text.push_str(&block);
        included += 1;
    }
    let rest = comments.len() - included;
    if rest > 0 {
        text.push_str(&format!("\n({rest} more notes not included)\n"));
    }
    (text, included)
}

pub fn is_stale(comment: &DiffComment, texts: &[&str]) -> bool {
    let n = comment.snippet.len();
    if n == 0 {
        return false;
    }
    if texts.len() < n {
        return true;
    }
    !texts.windows(n).any(|w| w.iter().zip(&comment.snippet).all(|(t, s)| cut(t) == *s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(path: &str, a: Option<u32>, b: Option<u32>, text: &str) -> DiffComment {
        DiffComment { id: 1, path: path.into(), start_line: a, end_line: b, snippet: snippet(["let x = 1;", "x += 2;"]), text: text.into(), side: None, stale: false }
    }

    #[test]
    fn prompt_lists_locations_and_caps() {
        let (p, n) = build_prompt(&[note("src/a.rs", Some(3), Some(4), "rename"), note("b.rs", Some(9), Some(9), "why?\nexplain")], "orrery");
        assert_eq!(n, 2);
        assert!(p.contains("1. src/a.rs:3-4\n   > let x = 1;\n   > x += 2;\n   rename"));
        assert!(p.contains("2. b.rs:9\n"));
        assert!(p.contains("   why?\n   explain"));
        let many: Vec<_> = (0..200).map(|i| note(&format!("f{i}.rs"), Some(i), None, &"x".repeat(80))).collect();
        let (p, n) = build_prompt(&many, "r");
        assert!(p.chars().count() <= PROMPT_MAX);
        assert!(n < 200 && p.contains("more notes not included"));
        assert_eq!(note("p", None, None, "").location(), "p");
    }

    #[test]
    fn only_old_side_notes_say_their_numbers_are_old() {
        let old = DiffComment { side: Some(Side::Left), ..note("a.rs", Some(2), None, "t") };
        let new = DiffComment { side: Some(Side::Right), ..note("b.rs", Some(2), None, "t") };
        let (p, _) = build_prompt(&[old, new], "r");
        assert!(p.contains(&format!("1. a.rs:2{OLD_SIDE}\n")));
        assert!(p.contains("2. b.rs:2\n"));
    }

    #[test]
    fn snippet_and_stale() {
        let long = "y".repeat(500);
        assert_eq!(snippet(["a", "b", "c", "d", "e"]).len(), SNIPPET_LINES);
        assert_eq!(snippet([long.as_str()])[0].chars().count(), SNIPPET_COLS);
        let c = note("a", Some(1), Some(2), "t");
        assert!(!is_stale(&c, &["fn a()", "let x = 1;", "x += 2;"]));
        assert!(is_stale(&c, &["let x = 1;", "x += 3;"]));
        assert!(is_stale(&c, &["let x = 1;"]));
    }
}
