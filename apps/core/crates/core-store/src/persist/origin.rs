pub const MINE: &str = "mine";
pub const MACHINE: &str = "machine";

fn norm(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

pub fn temp_cwd(cwd: &str) -> bool {
    let p = norm(cwd);
    let p = p.trim_end_matches('/');
    const ROOTS: [&str; 5] = ["/tmp", "/private/tmp", "/var/tmp", "/var/folders", "/private/var/folders"];
    if ROOTS.iter().any(|r| p == *r || p.strip_prefix(r).is_some_and(|rest| rest.starts_with('/'))) {
        return true;
    }
    p.contains("/appdata/local/temp") || p.contains("/ccm-e2e") || p.contains("/ccm-e2e-")
}

pub fn machine_title(title: &str) -> bool {
    let t = title.trim().to_lowercase();
    if t.is_empty() {
        return false;
    }
    let first = t.split(|c: char| !c.is_alphanumeric()).find(|w| !w.is_empty()).unwrap_or("");
    first == "e2e" || t.contains("e2e child") || t.contains("ene child") || starts_wp(&t)
}

fn starts_wp(t: &str) -> bool {
    let Some(rest) = t.strip_prefix("wp") else { return false };
    let mut chars = rest.chars();
    matches!(chars.next(), Some('-' | '/' | ' ')) && chars.next().is_some_and(|c| c.is_ascii_digit())
}

pub fn machine_branch(branch: &str) -> bool {
    branch.trim().starts_with("wp/")
}

pub fn classify(cwd: Option<&str>, title: &str, branch: Option<&str>) -> &'static str {
    if cwd.is_some_and(temp_cwd) || machine_title(title) || branch.is_some_and(machine_branch) {
        MACHINE
    } else {
        MINE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_dirs_are_machine() {
        for c in ["/tmp/x", "/private/var/folders/ab/T/ccm-e2e-1", "/var/folders/zz", "C:\\Users\\me\\AppData\\Local\\Temp\\foo", "/tmp"] {
            assert_eq!(classify(Some(c), "work", None), MACHINE, "{c}");
        }
    }

    #[test]
    fn real_projects_stay_mine() {
        for c in ["/Users/jin/work/web/Orrery", "/Users/jin/work/tools/jin-workflow", "F:\\work\\Orrery", "/Users/jin/tmpfiles/app", "/Users/jin/work/e2e-tools"] {
            assert_eq!(classify(Some(c), "jin-workflow-1a2b", Some("main")), MINE, "{c}");
        }
        assert_eq!(classify(None, "Cập nhật jin-workflow", None), MINE);
        assert_eq!(classify(Some("/Users/jin"), "orrery-7", Some("HEAD")), MINE);
    }

    #[test]
    fn titles_and_branches() {
        assert_eq!(classify(None, "E2E Child", None), MACHINE);
        assert_eq!(classify(None, "ENE Child", None), MACHINE);
        assert_eq!(classify(None, "e2e-claude", None), MACHINE);
        assert_eq!(classify(None, "WP-3 gate", None), MACHINE);
        assert_eq!(classify(None, "wpa cleanup", None), MINE);
        assert_eq!(classify(None, "fix", Some("wp/3-gate")), MACHINE);
        assert_eq!(classify(None, "fix", Some("wpx/3")), MINE);
        assert_eq!(classify(None, "", None), MINE);
    }
}
