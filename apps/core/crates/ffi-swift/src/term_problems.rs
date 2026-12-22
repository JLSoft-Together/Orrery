use term_core::problems::parse_terminal_problems;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TermProblemDto {
    pub file: String,
    pub line: u64,
    pub col: u64,
    pub message: String,
    pub severity: String,
}

#[uniffi::export]
pub fn terminal_problems(lines: Vec<String>, cwd: String) -> Vec<TermProblemDto> {
    let cwd = (!cwd.is_empty()).then_some(cwd);
    parse_terminal_problems(&lines, cwd.as_deref())
        .errors
        .into_iter()
        .map(|p| TermProblemDto { file: p.file, line: p.line, col: p.col, message: p.message, severity: p.severity.as_str().to_owned() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiler_lines_become_problems_under_the_run_folder() {
        let out = terminal_problems(vec!["\u{1b}[31msrc/a.ts(3,7): error TS1005: ';' expected.\u{1b}[0m".to_owned(), "all good".to_owned()], "/w/app".to_owned());
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].file.as_str(), out[0].line, out[0].col, out[0].severity.as_str()), ("/w/app/src/a.ts", 3, 7, "error"));
        assert!(terminal_problems(Vec::new(), String::new()).is_empty());
    }
}
