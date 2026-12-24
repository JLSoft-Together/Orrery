use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowInfo {
    pub text: String,
    pub end: i64,
    pub wrapped: bool,
}

pub type Rows<'a> = &'a dyn Fn(i64) -> Option<Rc<RowInfo>>;

const WRAP_SLACK: i64 = 8;
const MAX_URL_ROWS: usize = 64;

pub const fn max_url_rows() -> usize {
    MAX_URL_ROWS
}

pub fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

pub fn is_decor(c: char) -> bool {
    is_space(c) || ('\u{2500}'..='\u{257f}').contains(&c)
}

fn url_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~:/?#[]@!$&'()*+,;=%".contains(c)
}

fn url_chars(s: &str) -> bool {
    !s.is_empty() && s.chars().all(url_char)
}

fn has_url_start(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    l.contains("http://") || l.contains("https://")
}

fn first8(s: &str) -> String {
    s.chars().take(8).collect()
}

fn trailing_run(row: &RowInfo) -> &str {
    row.text.trim_end_matches(is_decor).rsplit(is_space).next().unwrap_or("")
}

fn leading_run(row: &RowInfo) -> &str {
    row.text.trim_start_matches(is_decor).split(is_space).next().unwrap_or("")
}

fn cut_at_edge(rows: Rows, y: i64, cols: i64) -> bool {
    let (Some(a), Some(b)) = (rows(y), rows(y + 1)) else {
        return false;
    };
    if b.wrapped || a.end < cols - WRAP_SLACK {
        return false;
    }
    let run = trailing_run(&a);
    let next = leading_run(&b);
    !run.is_empty() && !next.is_empty() && url_chars(run) && url_chars(next) && !has_url_start(&first8(next))
}

fn url_starts_above(rows: Rows, y: i64, cols: i64, depth: usize) -> bool {
    let Some(row) = rows(y) else { return false };
    if depth > MAX_URL_ROWS {
        return false;
    }
    let run = trailing_run(&row);
    if run.is_empty() || !url_chars(run) {
        return false;
    }
    if has_url_start(run) {
        return true;
    }
    if run != row.text.trim_start_matches(is_decor).trim_end_matches(is_decor) {
        return false;
    }
    if row.wrapped {
        return url_starts_above(rows, y - 1, cols, depth + 1);
    }
    cut_at_edge(rows, y - 1, cols) && url_starts_above(rows, y - 1, cols, depth + 1)
}

pub fn ends_at_edge(rows: Rows, y: i64, cols: i64) -> bool {
    rows(y).is_some_and(|a| a.end >= cols - WRAP_SLACK)
}

pub fn breaks_inside_url(rows: Rows, y: i64, cols: i64) -> bool {
    cut_at_edge(rows, y, cols) && url_starts_above(rows, y, cols, 0)
}
