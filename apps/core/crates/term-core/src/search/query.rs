use regex::{Regex, RegexBuilder};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub regex: bool,
}

pub type Compiled = Option<Result<Regex, String>>;

pub fn compile_query(query: &str, opts: SearchOptions) -> Compiled {
    if query.is_empty() {
        return None;
    }
    let pattern = if opts.regex { query.to_string() } else { regex::escape(query) };
    Some(RegexBuilder::new(&pattern).case_insensitive(!opts.case_sensitive).build().map_err(|e| e.to_string()))
}
