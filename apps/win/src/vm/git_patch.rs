#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiffPatch {
    pub header: Vec<String>,
    pub hunks: Vec<Vec<String>>,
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

    pub fn patch(&self, hunk: usize) -> Option<String> {
        if !self.can_apply() {
            return None;
        }
        let h = self.hunks.get(hunk)?;
        let mut out = self.header.join("\n");
        out.push('\n');
        out.push_str(&h.join("\n"));
        out.push('\n');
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
        assert_eq!(p.patch(1).as_deref(), Some("diff --git a/x b/x\nindex 1..2 100644\n--- a/x\n+++ b/x\n@@ -9 +9 @@\n-y\n+z\n\\ No newline at end of file\n"));
        assert_eq!(p.preview(0, 2), ["-a", "+b"]);
        assert!(p.patch(2).is_none());
        assert!(!DiffPatch::parse("Binary files differ\n").can_apply());
    }
}
