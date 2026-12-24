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

pub fn plan(paths: &[PathBuf], terminal_ready: bool) -> DropAction {
    if !terminal_ready {
        return DropAction::Ignore;
    }
    let mut seen = std::collections::BTreeSet::new();
    let quoted: Vec<String> = paths
        .iter()
        .take(DROP_MAX)
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|p| !p.is_empty() && !p.chars().any(char::is_control) && !p.contains('"'))
        .filter(|p| seen.insert(p.clone()))
        .map(|p| quote_path(&p))
        .collect();
    if quoted.is_empty() {
        return DropAction::Ignore;
    }
    DropAction::Paste(format!("{} ", quoted.join(" ")))
}
