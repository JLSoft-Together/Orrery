use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LaunchAgent {
    #[default]
    Claude,
    Codex,
    Shell,
}

pub const DEFAULT_MODEL: &str = "default";
pub const REVIEW_COMMAND: &str = "codex review --uncommitted";

impl LaunchAgent {
    pub const ALL: [LaunchAgent; 3] = [LaunchAgent::Claude, LaunchAgent::Codex, LaunchAgent::Shell];

    pub fn program(self) -> Option<&'static str> {
        match self {
            LaunchAgent::Claude => Some("claude"),
            LaunchAgent::Codex => Some("codex"),
            LaunchAgent::Shell => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            LaunchAgent::Claude => "claude",
            LaunchAgent::Codex => "codex",
            LaunchAgent::Shell => "shell",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            LaunchAgent::Claude => "sbar.claude",
            LaunchAgent::Codex => "sbar.codex",
            LaunchAgent::Shell => "launch.shell",
        }
    }

    pub fn models(self) -> &'static [&'static str] {
        match self {
            LaunchAgent::Claude => &[DEFAULT_MODEL, "opus", "sonnet", "haiku"],
            LaunchAgent::Codex => &[DEFAULT_MODEL, "gpt-5-codex", "gpt-5"],
            LaunchAgent::Shell => &[],
        }
    }

    pub fn supports_new_worktree(self) -> bool {
        self == LaunchAgent::Claude
    }

    fn model_flag(self) -> &'static str {
        if self == LaunchAgent::Codex { "-m" } else { "--model" }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum WorktreeChoice {
    #[default]
    Root,
    Existing(String),
    New(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchRequest {
    pub machine: String,
    pub cwd: Option<String>,
    pub agent: LaunchAgent,
    pub model: Option<String>,
    pub worktree: WorktreeChoice,
}

impl LaunchRequest {
    pub fn local(cwd: Option<String>, agent: LaunchAgent) -> LaunchRequest {
        LaunchRequest { machine: crate::vm::machines::LOCAL_ID.into(), cwd, agent, model: None, worktree: WorktreeChoice::Root }
    }

    pub fn command(&self) -> Option<String> {
        let mut cmd = self.agent.program()?.to_owned();
        if let Some(m) = self.model.as_deref().filter(|m| *m != DEFAULT_MODEL && self.agent.models().contains(m)) {
            cmd.push_str(&format!(" {} {m}", self.agent.model_flag()));
        }
        if let WorktreeChoice::New(branch) = &self.worktree
            && self.agent.supports_new_worktree()
        {
            cmd.push_str(" --worktree");
            if valid_branch(branch) {
                cmd.push(' ');
                cmd.push_str(branch);
            }
        }
        is_safe(&cmd).then_some(cmd)
    }

    pub fn cwd(&self) -> Option<String> {
        match &self.worktree {
            WorktreeChoice::Existing(p) => Some(p.clone()),
            _ => self.cwd.clone(),
        }
    }
}

pub fn valid_branch(b: &str) -> bool {
    !b.is_empty()
        && b.len() <= 80
        && !b.starts_with(['-', '/', '.'])
        && !b.ends_with(['/', '.'])
        && !b.contains("..")
        && b.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/'))
}

pub fn is_safe(command: &str) -> bool {
    let tokens: Vec<&str> = command.split(' ').collect();
    !tokens.is_empty() && tokens.iter().all(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/')))
}

pub fn launch_argv(command: &str, windows: bool, shell: Option<&str>) -> Vec<String> {
    if windows {
        let mut v: Vec<String> = vec!["cmd.exe".into(), "/K".into()];
        v.extend(command.split(' ').map(str::to_owned));
        return v;
    }
    let sh = shell.filter(|s| !s.is_empty()).unwrap_or("/bin/sh");
    vec![sh.into(), "-l".into(), "-c".into(), format!("{command}; exec {sh} -l")]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argv_per_os() {
        assert_eq!(launch_argv("claude", true, None), ["cmd.exe", "/K", "claude"]);
        assert_eq!(launch_argv("claude --model opus", true, None), ["cmd.exe", "/K", "claude", "--model", "opus"]);
        assert_eq!(launch_argv("codex", false, Some("/bin/zsh")), ["/bin/zsh", "-l", "-c", "codex; exec /bin/zsh -l"]);
        assert_eq!(launch_argv("codex", false, None)[0], "/bin/sh");
        assert_eq!(LaunchAgent::Shell.program(), None);
    }

    #[test]
    fn command_lines() {
        let mut r = LaunchRequest::local(Some("/r".into()), LaunchAgent::Claude);
        assert_eq!(r.command().as_deref(), Some("claude"));
        r.model = Some("opus".into());
        r.worktree = WorktreeChoice::New("feat/x".into());
        assert_eq!(r.command().as_deref(), Some("claude --model opus --worktree feat/x"));
        r.worktree = WorktreeChoice::New(String::new());
        assert_eq!(r.command().as_deref(), Some("claude --model opus --worktree"));
        r.worktree = WorktreeChoice::New("x; rm -rf".into());
        assert_eq!(r.command().as_deref(), Some("claude --model opus --worktree"));
        r.agent = LaunchAgent::Codex;
        r.model = Some("gpt-5".into());
        assert_eq!(r.command().as_deref(), Some("codex -m gpt-5"));
        r.model = Some("opus".into());
        assert_eq!(r.command().as_deref(), Some("codex"));
        r.worktree = WorktreeChoice::Existing("/r-wt/a".into());
        assert_eq!(r.cwd().as_deref(), Some("/r-wt/a"));
        r.agent = LaunchAgent::Shell;
        assert_eq!(r.command(), None);
        assert!(is_safe(REVIEW_COMMAND));
        assert!(!is_safe("a  b") && !is_safe("a;b"));
        assert!(valid_branch("fix/crop-oom") && !valid_branch("-x") && !valid_branch("a..b") && !valid_branch(""));
    }
}
