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

pub fn heal_enabled(release: bool, no_single: bool) -> bool {
    release && !no_single
}

pub fn install_dirs(exe: &str, local_app_data: Option<&str>, program_files: Option<&str>) -> Vec<String> {
    let exe = exe.replace('/', "\\");
    let mut out = Vec::new();
    if let Some(parent) = exe.rsplit_once('\\').map(|(d, _)| d.to_owned()).filter(|d| !d.is_empty()) {
        out.push(parent);
    }
    let join = |root: &str, tail: &str| format!("{}\\{tail}", root.trim_end_matches(['\\', '/']));
    if let Some(root) = local_app_data.filter(|r| !r.is_empty()) {
        out.push(join(root, "Orrery"));
        out.push(join(root, "Programs\\Orrery"));
    }
    if let Some(root) = program_files.filter(|r| !r.is_empty()) {
        out.push(join(root, "Orrery"));
    }
    out.dedup();
    out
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

    #[test]
    fn install_dirs_cover_exe_folder_and_own_roots_only() {
        let dirs = install_dirs(r"C:\Users\a\AppData\Local\Programs\Orrery\orrery-win.exe", Some(r"C:\Users\a\AppData\Local\"), Some(r"C:\Program Files"));
        assert!(dirs.contains(&r"C:\Users\a\AppData\Local\Programs\Orrery".to_owned()));
        assert!(dirs.contains(&r"C:\Users\a\AppData\Local\Orrery".to_owned()));
        assert!(dirs.contains(&r"C:\Program Files\Orrery".to_owned()));
        assert!(!dirs.iter().any(|d| d.contains("Preview")));
        assert_eq!(install_dirs("orrery.exe", None, Some("")), Vec::<String>::new());
    }

    #[test]
    fn heal_only_in_release_without_the_e2e_flag() {
        assert!(heal_enabled(true, false));
        assert!(!heal_enabled(false, false) && !heal_enabled(true, true));
    }

    #[cfg(feature = "host")]
    #[test]
    fn heal_rewrites_own_moved_value_but_respects_task_manager_and_other_channel() {
        use host_core::autostart::{approved_bytes, installer_may_rewrite, run_value};
        let exe = r"C:\Users\a\AppData\Local\Programs\Orrery\orrery-win.exe";
        let dirs = install_dirs(exe, Some(r"C:\Users\a\AppData\Local"), Some(r"C:\Program Files"));
        let refs: Vec<&str> = dirs.iter().map(String::as_str).collect();
        let old = run_value(r"C:\Users\a\AppData\Local\Orrery\old.exe");
        assert!(installer_may_rewrite(old.as_deref(), None, &refs));
        assert!(installer_may_rewrite(old.as_deref(), Some(&approved_bytes(true, 0)), &refs));
        assert!(!installer_may_rewrite(old.as_deref(), Some(&approved_bytes(false, 9)), &refs));
        let preview = run_value(r"C:\Users\a\AppData\Local\Programs\Orrery Preview\orrery-win.exe");
        assert!(!installer_may_rewrite(preview.as_deref(), None, &refs));
        assert!(!installer_may_rewrite(None, None, &refs));
        assert_eq!(run_value(exe).as_deref(), run_command(exe).as_deref());
    }
}
