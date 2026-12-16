use super::links::{RegValue, scheme_values};

pub const AGENT_SCHEME: &str = "agent-monitor";
pub const AGENT_KEY: &str = "Software\\Classes\\agent-monitor";
pub const AGENT_COMMAND_KEY: &str = "Software\\Classes\\agent-monitor\\shell\\open\\command";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Dev,
    Preview,
    Stable,
}

#[cfg(feature = "host")]
pub fn current_build() -> Build {
    if cfg!(debug_assertions) {
        return Build::Dev;
    }
    match host_core::channel::Channel::current() {
        host_core::channel::Channel::Preview => Build::Preview,
        _ => Build::Stable,
    }
}

#[cfg(not(feature = "host"))]
pub fn current_build() -> Build {
    if cfg!(debug_assertions) { Build::Dev } else { Build::Stable }
}

pub fn exe_of_command(cmd: &str) -> Option<String> {
    let cmd = cmd.trim();
    let exe = match cmd.strip_prefix('"') {
        Some(rest) => rest.split('"').next()?,
        None => cmd.split_whitespace().next()?,
    };
    (!exe.is_empty()).then(|| exe.to_owned())
}

pub fn should_write(build: Build, env: Option<&str>, existing_command: Option<&str>, exe_exists: impl Fn(&str) -> bool) -> bool {
    if env == Some("0") {
        return false;
    }
    match build {
        Build::Dev => false,
        Build::Stable => true,
        Build::Preview => match existing_command.and_then(exe_of_command) {
            None => true,
            Some(exe) => !exe_exists(&exe),
        },
    }
}

pub fn agent_values(exe: &str) -> Option<Vec<RegValue>> {
    scheme_values(AGENT_KEY, "URL:Agent Monitor", exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "\"C:\\Old\\orrery.exe\" \"%1\"";

    #[test]
    fn stable_always_rewrites_even_when_another_exe_owns_the_key() {
        assert!(should_write(Build::Stable, None, None, |_| true));
        assert!(should_write(Build::Stable, None, Some(OLD), |_| true));
    }

    #[test]
    fn preview_writes_only_when_missing_or_exe_gone() {
        assert!(should_write(Build::Preview, None, None, |_| true));
        assert!(should_write(Build::Preview, None, Some(""), |_| true));
        assert!(should_write(Build::Preview, None, Some(OLD), |_| false));
        assert!(!should_write(Build::Preview, None, Some(OLD), |p| p == "C:\\Old\\orrery.exe"));
    }

    #[test]
    fn dev_never_writes_and_env_zero_disables_all() {
        assert!(!should_write(Build::Dev, None, None, |_| false));
        assert!(!should_write(Build::Dev, Some("1"), None, |_| false));
        assert!(!should_write(Build::Stable, Some("0"), None, |_| false));
        assert!(!should_write(Build::Preview, Some("0"), None, |_| false));
    }

    #[test]
    fn exe_is_read_from_quoted_or_bare_command() {
        assert_eq!(exe_of_command(OLD).as_deref(), Some("C:\\Old\\orrery.exe"));
        assert_eq!(exe_of_command("C:\\a.exe %1").as_deref(), Some("C:\\a.exe"));
        assert_eq!(exe_of_command("  "), None);
        assert_eq!(exe_of_command("\"\" x"), None);
    }

    #[test]
    fn agent_values_point_at_exe_with_percent_one() {
        let v = agent_values("C:\\Orrery\\orrery-win.exe").expect("values");
        assert_eq!(v.len(), 4);
        assert_eq!(v[0].key, AGENT_KEY);
        assert_eq!(v[0].value, "URL:Agent Monitor");
        assert_eq!((v[1].name, v[1].value.as_str()), ("URL Protocol", ""));
        assert_eq!(v[3].key, AGENT_COMMAND_KEY);
        assert_eq!(v[3].value, "\"C:\\Orrery\\orrery-win.exe\" \"%1\"");
        assert!(agent_values("a\"b").is_none());
        assert_eq!(AGENT_SCHEME, "agent-monitor");
    }
}
