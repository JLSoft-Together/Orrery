use super::git::GitPatchAction;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffPatch {
    pub header: Vec<String>,
    pub hunks: Vec<Vec<String>>,
}

fn start_and_count(range: &str) -> Option<(usize, &str)> {
    let (start, count) = range.split_once(',').map_or((range, ""), |(s, _)| (s, &range[s.len()..]));
    Some((start.parse().ok()?, count))
}

fn anchored(head: &str, action: GitPatchAction) -> Option<String> {
    let (ranges, tail) = head.strip_prefix("@@ -")?.split_once(" @@")?;
    let (old, new) = ranges.split_once(" +")?;
    let ((old_at, old_count), (new_at, new_count)) = (start_and_count(old)?, start_and_count(new)?);
    if old_at == 0 || new_at == 0 {
        return Some(head.to_owned());
    }
    let at = if action == GitPatchAction::Stage { old_at } else { new_at };
    Some(format!("@@ -{at}{old_count} +{at}{new_count} @@{tail}"))
}

impl DiffPatch {
    pub fn parse(unified: &str) -> DiffPatch {
        let mut p = DiffPatch::default();
        for line in unified.split('\n') {
            if line.starts_with("@@") {
                p.hunks.push(vec![line.to_owned()]);
            } else if let Some(h) = p.hunks.last_mut() {
                if line.starts_with(['+', '-', ' ', '\\']) {
                    h.push(line.to_owned());
                }
            } else if !line.is_empty() {
                p.header.push(line.to_owned());
            }
        }
        p
    }

    pub fn can_apply(&self) -> bool {
        self.header.iter().any(|l| l.starts_with("--- ")) && self.header.iter().any(|l| l.starts_with("+++ ")) && !self.hunks.is_empty()
    }

    pub fn patch(&self, hunk: usize, action: GitPatchAction) -> Option<String> {
        if !self.can_apply() {
            return None;
        }
        let h = self.hunks.get(hunk)?;
        let mut out = self.header.join("\n");
        out.push('\n');
        for (i, line) in h.iter().enumerate() {
            out.push_str(&if i == 0 { anchored(line, action)? } else { line.clone() });
            out.push('\n');
        }
        Some(out)
    }

    pub fn preview(&self, hunk: usize, max: usize) -> Vec<String> {
        self.hunks.get(hunk).map(|h| h.iter().skip(1).take(max).cloned().collect()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_hunks_and_builds_patches() {
        let raw = "diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n-a\n+b\n c\n@@ -9 +9 @@\n-y\n+z\n\\ No newline at end of file\n";
        let p = DiffPatch::parse(raw);
        assert_eq!(p.header.len(), 4);
        assert_eq!(p.hunks.len(), 2);
        assert_eq!(p.patch(1, GitPatchAction::Stage).as_deref(), Some("diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -9 +9 @@\n-y\n+z\n\\ No newline at end of file\n"));
        assert_eq!(p.preview(0, 2), ["-a", "+b"]);
        assert!(p.patch(2, GitPatchAction::Stage).is_none());
        assert!(!DiffPatch::parse("Binary files differ\n").can_apply());
    }

    #[test]
    fn a_single_hunk_points_at_the_side_it_is_applied_to() {
        let head = "@@ -20,7 +29,8 @@ fn x() {";
        assert_eq!(anchored(head, GitPatchAction::Stage).as_deref(), Some("@@ -20,7 +20,8 @@ fn x() {"));
        assert_eq!(anchored(head, GitPatchAction::Discard).as_deref(), Some("@@ -29,7 +29,8 @@ fn x() {"));
        assert_eq!(anchored(head, GitPatchAction::Unstage).as_deref(), Some("@@ -29,7 +29,8 @@ fn x() {"));
        assert_eq!(anchored("@@ -9 +12 @@", GitPatchAction::Stage).as_deref(), Some("@@ -9 +9 @@"));
        assert_eq!(anchored("@@ -0,0 +1,3 @@", GitPatchAction::Discard).as_deref(), Some("@@ -0,0 +1,3 @@"));
        assert_eq!(anchored("@@ broken", GitPatchAction::Stage), None);
    }
}
