pub fn matching(rules: &[String], text: &str) -> Option<String> {
    let lines: Vec<String> = std::iter::once(text.trim().to_owned()).chain(text.lines().map(|l| l.trim().to_owned())).filter(|l| !l.is_empty()).collect();
    rules.iter().find(|rule| lines.iter().any(|l| simple_match(rule, l))).cloned()
}

fn simple_match(rule: &str, line: &str) -> bool {
    let lower = line.to_lowercase();
    match rule {
        r if r.contains("push") && r.contains("force") => lower.contains("git push") && (lower.contains(" -f") || lower.contains("--force")),
        r if r.contains("reset") => lower.contains("reset --hard"),
        r if r.contains("rm") && r.contains("rf") => lower.split_whitespace().any(|w| w == "rm") && lower.split_whitespace().any(|w| w.starts_with('-') && (w.contains("rf") || w.contains("fr"))),
        r if r.contains("clean") => lower.contains("git clean -") && lower.split_whitespace().any(|w| w.starts_with('-') && w.contains('f')),
        r if r.contains("drop") => lower.contains("drop table") || lower.contains("drop database"),
        r if r.contains("branch") => lower.contains("git branch -d"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::DEFAULT_RULES;

    fn rules() -> Vec<String> {
        DEFAULT_RULES.iter().map(|r| (*r).to_owned()).collect()
    }

    #[test]
    fn flags_destructive_commands() {
        assert!(matching(&rules(), "git push origin main --force").is_some());
        assert!(matching(&rules(), "run: rm -rf build").is_some());
        assert!(matching(&rules(), "git reset --hard HEAD~1").is_some());
        assert!(matching(&rules(), "DROP TABLE users").is_some());
    }

    #[test]
    fn leaves_safe_commands() {
        assert!(matching(&rules(), "git push origin main").is_none());
        assert!(matching(&rules(), "rm notes.txt").is_none());
        assert!(matching(&rules(), "explain the diff").is_none());
    }
}
