use core_vm::editor::problems::ProblemRun;
use core_vm::git_view::changes::path_key;
use std::collections::HashSet;

pub fn root_prefix(root: &str, mac: bool) -> String {
    let mut prefix = path_key(root, mac);
    if !prefix.ends_with('/') {
        prefix.push('/');
    }
    prefix
}

pub fn within_root(path: &str, root: &str) -> bool {
    let mac = cfg!(target_os = "macos");
    let prefix = root_prefix(root, mac);
    let key = path_key(path, mac);
    key.starts_with(&prefix) || key == prefix.trim_end_matches('/')
}

pub fn dedupe(mut runs: Vec<ProblemRun>) -> Vec<ProblemRun> {
    let mac = cfg!(target_os = "macos");
    let mut seen = HashSet::new();
    for run in &mut runs {
        run.errors.retain(|e| seen.insert((path_key(&e.file, mac), e.line as i64, e.message.trim().to_owned())));
    }
    runs.retain(|r| !r.errors.is_empty());
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_vm::editor::problems::Problem;

    fn run(label: &str, items: &[(&str, f64, f64, &str)]) -> ProblemRun {
        let errors = items.iter().map(|(f, line, col, m)| Problem { file: (*f).into(), line: *line, col: *col, message: (*m).into(), severity: "error".into() }).collect();
        ProblemRun { label: label.into(), at: 1.0, errors }
    }

    #[test]
    fn the_same_file_line_and_message_shows_once_across_sources() {
        let out = dedupe(vec![run("a", &[("/r/a.ts", 1.0, 5.0, "bad")]), run("b", &[("/r/a.ts", 1.0, 1.0, "bad "), ("/r/a.ts", 2.0, 1.0, "bad")]), run("c", &[("/r/a.ts", 1.0, 1.0, "bad")])]);
        let got: Vec<(&str, usize)> = out.iter().map(|r| (r.label.as_str(), r.errors.len())).collect();
        assert_eq!(got, [("a", 1), ("b", 1)]);
    }

    #[test]
    fn a_folder_holds_itself_and_its_children_but_not_its_siblings() {
        assert!(within_root("/r", "/r"));
        assert!(within_root("/r/sub", "/r/"));
        assert!(!within_root("/rx", "/r"));
        assert!(!within_root("/", "/r"));
    }
}
