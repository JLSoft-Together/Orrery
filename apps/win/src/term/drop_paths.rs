use crate::vm::doc_links::below;
use std::path::PathBuf;

pub const DROP_MAX: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropAction {
    Paste(String),
    Ignore,
}

pub fn quote_path(p: &str) -> String {
    if p.contains(char::is_whitespace) { format!("\"{p}\"") } else { p.to_owned() }
}

fn usable(p: &str) -> bool {
    !p.is_empty() && !p.chars().any(char::is_control) && !p.contains('"')
}

pub fn mention(path: &str, is_dir: bool, cwd: Option<&str>) -> Option<String> {
    if !usable(path) {
        return None;
    }
    let shown = cwd.filter(|c| !c.is_empty()).and_then(|c| below(c, path)).filter(|r| !r.is_empty()).unwrap_or(path);
    let mut shown = if cfg!(windows) { shown.replace('\\', "/") } else { shown.to_owned() };
    if is_dir && !shown.ends_with('/') {
        shown.push('/');
    }
    Some(format!("@{} ", quote_path(&shown)))
}

pub fn plan(paths: &[PathBuf], terminal_ready: bool) -> DropAction {
    if !terminal_ready {
        return DropAction::Ignore;
    }
    let mut seen = std::collections::BTreeSet::new();
    let quoted: Vec<String> = paths
        .iter()
        .take(DROP_MAX)
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|p| usable(p))
        .filter(|p| seen.insert(p.clone()))
        .map(|p| quote_path(&p))
        .collect();
    if quoted.is_empty() {
        return DropAction::Ignore;
    }
    DropAction::Paste(format!("{} ", quoted.join(" ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mention_is_relative_to_the_pane_folder_and_quoted_when_needed() {
        assert_eq!(mention("/r/src/a.rs", false, Some("/r")).as_deref(), Some("@src/a.rs "));
        assert_eq!(mention("/r/src", true, Some("/r/")).as_deref(), Some("@src/ "));
        assert_eq!(mention("/r/my docs/a.md", false, Some("/r")).as_deref(), Some("@\"my docs/a.md\" "));
    }

    #[test]
    fn a_path_outside_the_pane_folder_stays_absolute() {
        assert_eq!(mention("/other/a.rs", false, Some("/r")).as_deref(), Some("@/other/a.rs "));
        assert_eq!(mention("/r/a.rs", false, None).as_deref(), Some("@/r/a.rs "));
        assert_eq!(mention("/r", true, Some("/r")).as_deref(), Some("@/r/ "));
        assert_eq!(mention("/r/a\nb", false, Some("/r")), None);
    }

    #[cfg(windows)]
    #[test]
    fn windows_separators_become_slashes() {
        assert_eq!(mention("D:\\Code\\App\\src\\a.rs", false, Some("d:/code/app")).as_deref(), Some("@src/a.rs "));
    }
}
