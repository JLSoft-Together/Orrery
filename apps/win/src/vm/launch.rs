use core_vm::workspace::templates::{LaunchOptions, is_model_id};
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

    pub fn parse(id: &str) -> Option<LaunchAgent> {
        LaunchAgent::ALL.into_iter().find(|a| a.id() == id)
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
    pub options: LaunchOptions,
    pub prefill: Option<String>,
    pub account: Option<String>,
    pub project: Option<String>,
    pub resume: Option<String>,
}

impl LaunchRequest {
    pub fn local(cwd: Option<String>, agent: LaunchAgent) -> LaunchRequest {
        LaunchRequest { machine: crate::vm::machines::LOCAL_ID.into(), cwd, agent, model: None, worktree: WorktreeChoice::Root, options: LaunchOptions::default(), prefill: None, account: None, project: None, resume: None }
    }

    pub fn model_arg(&self) -> Option<String> {
        self.model.clone().filter(|m| m != DEFAULT_MODEL && self.agent.models().contains(&m.as_str()))
    }

    pub fn model_value(&self) -> Option<String> {
        self.options.model.clone().filter(|m| is_model_id(m) && m != DEFAULT_MODEL && is_safe(m)).or_else(|| self.model_arg())
    }

    pub fn command(&self) -> Option<String> {
        if let Some(id) = &self.resume {
            return resume_command(self.agent, id);
        }
        let mut cmd = self.agent.program()?.to_owned();
        if let Some(m) = self.model_value() {
            cmd.push_str(&format!(" {} {m}", self.agent.model_flag()));
        }
        if let Some(p) = &self.options.permission {
            cmd.push_str(&format!(" {} {p}", if self.agent == LaunchAgent::Codex { "-s" } else { "--permission-mode" }));
        }
        if let Some(e) = self.options.effort.as_ref().filter(|_| self.agent == LaunchAgent::Claude) {
            cmd.push_str(&format!(" --effort {e}"));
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

pub fn resume_command(agent: LaunchAgent, id: &str) -> Option<String> {
    if !core_vm::workspace::clean::is_agent_session_id(id) {
        return None;
    }
    let cmd = match agent {
        LaunchAgent::Claude => format!("claude --resume {id}"),
        LaunchAgent::Codex => format!("codex resume {id}"),
        LaunchAgent::Shell => return None,
    };
    is_safe(&cmd).then_some(cmd)
}

pub fn is_safe(command: &str) -> bool {
    let tokens: Vec<&str> = command.split(' ').collect();
    !tokens.is_empty() && tokens.iter().all(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/')))
}

pub fn shell_label(env_shell: Option<&str>, windows: bool) -> String {
    if windows {
        return "powershell".to_owned();
    }
    env_shell.and_then(|s| s.rsplit('/').next()).filter(|s| !s.is_empty()).unwrap_or("sh").to_owned()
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
    fn resume_replaces_the_flags_and_needs_a_bare_uuid() {
        let id = "11111111-2222-3333-4444-555555555555";
        let mut r = LaunchRequest::local(Some("/r".into()), LaunchAgent::Claude);
        r.model = Some("opus".into());
        r.resume = Some(id.into());
        assert_eq!(r.command().as_deref(), Some("claude --resume 11111111-2222-3333-4444-555555555555"));
        r.agent = LaunchAgent::Codex;
        assert_eq!(r.command().as_deref(), Some("codex resume 11111111-2222-3333-4444-555555555555"));
        r.agent = LaunchAgent::Shell;
        assert_eq!(r.command(), None);
        r.agent = LaunchAgent::Claude;
        r.resume = Some("1; rm -rf /".into());
        assert_eq!(r.command(), None);
        r.resume = Some(format!("{id}x"));
        assert_eq!(r.command(), None);
    }

    #[test]
    fn command_lines() {
        let mut r = LaunchRequest::local(Some("/r".into()), LaunchAgent::Claude);
        assert_eq!(r.command().as_deref(), Some("claude"));
        r.model = Some("opus".into());
        r.worktree = WorktreeChoice::New("feat/x".into());
        assert_eq!(r.command().as_deref(), Some("claude --model opus"));
        r.agent = LaunchAgent::Codex;
        r.model = Some("gpt-5".into());
        assert_eq!(r.command().as_deref(), Some("codex -m gpt-5"));
        r.model = Some("opus".into());
        assert_eq!(r.command().as_deref(), Some("codex"));
        assert_eq!(r.model_arg(), None);
        r.worktree = WorktreeChoice::Existing("/r-wt/a".into());
        assert_eq!(r.cwd().as_deref(), Some("/r-wt/a"));
        r.agent = LaunchAgent::Shell;
        assert_eq!(r.command(), None);
        assert!(is_safe(REVIEW_COMMAND));
        assert!(!is_safe("a  b") && !is_safe("a;b"));
    }
}
