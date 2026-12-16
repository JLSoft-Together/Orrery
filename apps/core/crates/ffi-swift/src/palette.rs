use core_vm::search::fuzzy::{fuzzy_filter, FilterOpts};
use core_vm::search::next::{bucket_of, cycle_next_scope, parse_next_prefix, scope_of_mode, BucketInput, NextPrefixMode, NextScope, BUCKET_ORDER};
use core_vm::search::palette::{match_files, match_text, searchable, Searchable};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SearchableDto {
    pub label: String,
    pub exact: String,
    pub hay: String,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FileHitDto {
    pub index: u32,
    pub item: String,
    pub score: f64,
    pub positions: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct FileMatchDto {
    pub hits: Vec<FileHitDto>,
    pub line: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NextPrefixDto {
    pub mode: Option<String>,
    pub text: String,
}

fn mode_of(s: &str) -> Option<NextPrefixMode> {
    Some(match s {
        "commands" => NextPrefixMode::Commands,
        "sessions" => NextPrefixMode::Sessions,
        "files" => NextPrefixMode::Files,
        "projects" => NextPrefixMode::Projects,
        "prompts" => NextPrefixMode::Prompts,
        _ => return None,
    })
}

fn mode_name(m: NextPrefixMode) -> &'static str {
    match m {
        NextPrefixMode::Commands => "commands",
        NextPrefixMode::Sessions => "sessions",
        NextPrefixMode::Files => "files",
        NextPrefixMode::Projects => "projects",
        NextPrefixMode::Prompts => "prompts",
    }
}

fn scope_of(s: &str) -> Option<NextScope> {
    Some(match s {
        "all" => NextScope::All,
        "sessions" => NextScope::Sessions,
        "files" => NextScope::Files,
        "commands" => NextScope::Commands,
        "projects" => NextScope::Projects,
        "prompts" => NextScope::Prompts,
        _ => return None,
    })
}

fn scope_name(s: NextScope) -> &'static str {
    match s {
        NextScope::All => "all",
        NextScope::Sessions => "sessions",
        NextScope::Files => "files",
        NextScope::Commands => "commands",
        NextScope::Projects => "projects",
        NextScope::Prompts => "prompts",
    }
}

#[uniffi::export]
pub fn palette_searchable(label: String, rest: Vec<String>) -> SearchableDto {
    let rest: Vec<Option<&str>> = rest.iter().map(|s| Some(s.as_str())).collect();
    let s = searchable(&label, &rest);
    SearchableDto { label: s.label, exact: s.exact, hay: s.hay }
}

#[uniffi::export]
pub fn palette_match_text(items: Vec<SearchableDto>, text: String) -> Vec<u32> {
    struct Row(Searchable, u32);
    impl AsRef<Searchable> for Row {
        fn as_ref(&self) -> &Searchable {
            &self.0
        }
    }
    let rows: Vec<Row> = items
        .into_iter()
        .enumerate()
        .map(|(i, d)| Row(Searchable { label: d.label, exact: d.exact, hay: d.hay }, i as u32))
        .collect();
    match_text(&rows, &text).into_iter().map(|r| r.1).collect()
}

fn index_of(files: &[String]) -> HashMap<&str, u32> {
    let mut map = HashMap::with_capacity(files.len());
    for (i, f) in files.iter().enumerate() {
        map.entry(f.as_str()).or_insert(i as u32);
    }
    map
}

#[uniffi::export]
pub fn palette_match_files(files: Vec<String>, text: String, min: Option<u32>, limit: Option<u32>) -> FileMatchDto {
    let m = match_files(&files, &text, min.map(|v| v as usize), limit.map(|v| v as usize));
    let idx = index_of(&files);
    let hits = m
        .hits
        .into_iter()
        .map(|h| FileHitDto { index: idx.get(h.item.as_str()).copied().unwrap_or(0), item: h.item, score: h.score, positions: h.positions.into_iter().map(|p| p as u32).collect() })
        .collect();
    FileMatchDto { hits, line: m.line }
}

#[uniffi::export]
pub fn palette_fuzzy_filter(items: Vec<String>, query: String, limit: Option<u32>, recent: Vec<String>) -> Vec<FileHitDto> {
    let opts = FilterOpts { limit: limit.map(|v| v as usize), recent };
    let idx = index_of(&items);
    fuzzy_filter(&items, &query, &opts)
        .into_iter()
        .map(|h| FileHitDto { index: idx.get(h.item.as_str()).copied().unwrap_or(0), item: h.item, score: h.score, positions: h.positions.into_iter().map(|p| p as u32).collect() })
        .collect()
}

#[uniffi::export]
pub fn palette_parse_next_prefix(query: String) -> NextPrefixDto {
    let p = parse_next_prefix(&query);
    NextPrefixDto { mode: p.mode.map(|m| mode_name(m).to_string()), text: p.text }
}

#[uniffi::export]
pub fn palette_scope_of_mode(mode: String) -> Option<String> {
    mode_of(&mode).map(|m| scope_name(scope_of_mode(m)).to_string())
}

#[uniffi::export]
pub fn palette_cycle_scope(current: String, delta: i32) -> String {
    let cur = scope_of(&current).unwrap_or(NextScope::Prompts);
    scope_name(cycle_next_scope(cur, delta)).to_string()
}

#[uniffi::export]
pub fn palette_session_bucket(status: String, attention: Option<String>, needs: Option<bool>) -> u8 {
    let b = bucket_of(&BucketInput { status, attention, needs });
    BUCKET_ORDER.iter().position(|x| *x == b).unwrap_or(BUCKET_ORDER.len() - 1) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(labels: &[&str]) -> Vec<SearchableDto> {
        labels.iter().map(|l| palette_searchable((*l).into(), Vec::new())).collect()
    }

    #[test]
    fn match_text_ranks_word_start_first_and_folds_marks() {
        let it = items(&["Split right", "New terminal", "Theme: Galaxy"]);
        assert_eq!(palette_match_text(it.clone(), "t".into()), vec![1, 2, 0]);
        assert_eq!(palette_match_text(it.clone(), "".into()), vec![0, 1, 2]);
        assert!(palette_match_text(it, "zz".into()).is_empty());
        let vi = items(&["Đăng nhập", "Cài đặt"]);
        assert_eq!(palette_match_text(vi.clone(), "dang".into()), vec![0]);
        assert_eq!(palette_match_text(vi, "đăng".into()), vec![0]);
    }

    #[test]
    fn searchable_joins_rest_and_folds() {
        let s = palette_searchable("Đăng".into(), vec!["Sub".into(), String::new()]);
        assert_eq!(s.exact, "đăng sub");
        assert_eq!(s.hay, "dang sub");
    }

    #[test]
    fn match_files_min_limit_and_index() {
        let files: Vec<String> = (0..80).map(|i| format!("src/m{i}.rs")).collect();
        assert!(palette_match_files(files.clone(), "m".into(), Some(2), Some(51)).hits.is_empty());
        let all = palette_match_files(files.clone(), String::new(), None, Some(51));
        assert_eq!(all.hits.len(), 51);
        let one = palette_match_files(files.clone(), "m7.rs".into(), Some(2), Some(51));
        let top = &one.hits[0];
        assert_eq!(files[top.index as usize], top.item);
        assert_eq!(top.item, "src/m7.rs");
    }

    #[test]
    fn fuzzy_filter_returns_indexes() {
        let items = vec!["a/b.rs".to_string(), "a/c.rs".to_string()];
        let hits = palette_fuzzy_filter(items, "c.rs".into(), Some(10), Vec::new());
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].index, 1);
    }

    #[test]
    fn prefix_cycle_and_scope_mapping() {
        let p = palette_parse_next_prefix("  @ foo ".into());
        assert_eq!((p.mode.as_deref(), p.text.as_str()), (Some("sessions"), "foo"));
        let none = palette_parse_next_prefix(" bar ".into());
        assert_eq!((none.mode, none.text.as_str()), (None, "bar"));
        assert_eq!(palette_parse_next_prefix(";x".into()).mode.as_deref(), Some("prompts"));
        assert_eq!(palette_scope_of_mode("projects".into()).as_deref(), Some("projects"));
        assert_eq!(palette_scope_of_mode("zzz".into()), None);
        assert_eq!(palette_cycle_scope("all".into(), -1), "projects");
        assert_eq!(palette_cycle_scope("projects".into(), 1), "all");
        assert_eq!(palette_cycle_scope("prompts".into(), 1), "all");
        assert_eq!(palette_cycle_scope("prompts".into(), -1), "commands");
    }

    #[test]
    fn bucket_order_index() {
        assert_eq!(palette_session_bucket("waiting".into(), None, None), 0);
        assert_eq!(palette_session_bucket("working".into(), None, None), 1);
        assert_eq!(palette_session_bucket("idle".into(), Some("done".into()), None), 2);
        assert_eq!(palette_session_bucket("stale".into(), None, None), 3);
    }
}
