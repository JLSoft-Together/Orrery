pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

pub fn run_value_name(release: bool) -> &'static str {
    if release { "Orrery" } else { "Orrery Win Dev" }
}

pub fn run_command(exe: &str) -> Option<String> {
    let exe = exe.trim();
    if exe.is_empty() || exe.contains('"') || exe.chars().any(char::is_control) {
        return None;
    }
    Some(format!("\"{exe}\" {}", core_instance::compat::HIDDEN_ARG))
}

pub fn is_enabled(current: Option<&str>, exe: &str) -> bool {
    match (current, run_command(exe)) {
        (Some(cur), Some(want)) => cur.trim().eq_ignore_ascii_case(&want),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_value_is_quoted_and_matches_only_this_exe() {
        let exe = r"C:\Program Files\Orrery\orrery-win.exe";
        let cmd = run_command(exe).unwrap_or_default();
        assert_eq!(cmd, "\"C:\\Program Files\\Orrery\\orrery-win.exe\" --hidden");
        assert!(is_enabled(Some(&cmd), exe));
        assert!(is_enabled(Some(&cmd.to_uppercase()), exe));
        assert!(!is_enabled(Some("\"C:\\other.exe\""), exe));
        assert!(!is_enabled(None, exe));
        assert!(run_command("").is_none() && run_command("a\"b").is_none() && run_command("a\nb").is_none());
        assert_ne!(run_value_name(true), run_value_name(false));
    }
}
