#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LaunchAgent {
    Claude,
    Codex,
    Shell,
}

impl LaunchAgent {
    pub const ALL: [LaunchAgent; 3] = [LaunchAgent::Claude, LaunchAgent::Codex, LaunchAgent::Shell];

    pub fn program(self) -> Option<&'static str> {
        match self {
            LaunchAgent::Claude => Some("claude"),
            LaunchAgent::Codex => Some("codex"),
            LaunchAgent::Shell => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            LaunchAgent::Claude => "sbar.claude",
            LaunchAgent::Codex => "sbar.codex",
            LaunchAgent::Shell => "launch.shell",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchRequest {
    pub machine: String,
    pub cwd: Option<String>,
    pub agent: LaunchAgent,
}

pub fn launch_argv(program: &str, windows: bool, shell: Option<&str>) -> Vec<String> {
    if windows {
        return vec!["cmd.exe".into(), "/K".into(), program.into()];
    }
    let sh = shell.filter(|s| !s.is_empty()).unwrap_or("/bin/sh");
    vec![sh.into(), "-l".into(), "-c".into(), format!("{program}; exec {sh} -l")]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argv_per_os() {
        assert_eq!(launch_argv("claude", true, None), ["cmd.exe", "/K", "claude"]);
        assert_eq!(launch_argv("codex", false, Some("/bin/zsh")), ["/bin/zsh", "-l", "-c", "codex; exec /bin/zsh -l"]);
        assert_eq!(launch_argv("codex", false, None)[0], "/bin/sh");
        assert_eq!(LaunchAgent::Shell.program(), None);
    }
}
