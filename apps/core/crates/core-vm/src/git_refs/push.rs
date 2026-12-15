use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BranchNameProblem {
    Empty,
    Space,
    Dash,
    Dots,
    Char,
    Slash,
    Lock,
    Long,
}

pub const PUSH_PREVIEW_MAX: usize = 100;

pub fn check_branch_name(name: Option<&str>) -> Result<(), BranchNameProblem> {
    let name = match name {
        Some(n) if !n.is_empty() => n,
        _ => return Err(BranchNameProblem::Empty),
    };
    if name.encode_utf16().count() > 200 {
        return Err(BranchNameProblem::Long);
    }
    if name.chars().any(crate::js::js_space) {
        return Err(BranchNameProblem::Space);
    }
    if name.starts_with('-') {
        return Err(BranchNameProblem::Dash);
    }
    if name.contains("..") || name.contains("@{") || name == "@" {
        return Err(BranchNameProblem::Dots);
    }
    if name.chars().any(|c| (c as u32) < 0x20 || c == '\u{7f}' || matches!(c, '~' | '^' | ':' | '?' | '*' | '[' | '\\')) {
        return Err(BranchNameProblem::Char);
    }
    if name.starts_with('/') || name.ends_with('/') || name.contains("//") || name.ends_with('.') || name.starts_with('.') || name.contains("/.") {
        return Err(BranchNameProblem::Slash);
    }
    if name.ends_with(".lock") || name.contains(".lock/") {
        return Err(BranchNameProblem::Lock);
    }
    Ok(())
}

pub fn push_args(local: &str, remote: &str, branch: &str, set_upstream: bool) -> Vec<String> {
    let mut out = vec!["push".to_string(), "--porcelain".to_string()];
    if set_upstream {
        out.push("--set-upstream".into());
    }
    out.push(remote.to_string());
    out.push(format!("refs/heads/{local}:refs/heads/{branch}"));
    out
}

pub fn push_command(local: &str, remote: &str, branch: &str, set_upstream: bool) -> String {
    let mut parts = vec!["git".to_string()];
    parts.extend(push_args(local, remote, branch, set_upstream));
    parts.join(" ")
}
