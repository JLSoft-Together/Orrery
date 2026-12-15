use serde::Serialize;

use super::model::{base_name, ellipsize, flat_first_line, scope_matches, SavedPrompt, SCOPE_ALL};
use crate::js::js_space;
use crate::text::fold;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PaletteRow {
    pub prompt: SavedPrompt,
    pub hint: String,
    pub local: bool,
}

pub fn first_line(body: &str, max: usize) -> String {
    ellipsize(&flat_first_line(body), max)
}

pub fn palette_rows(items: &[SavedPrompt], text: &str, cwd: Option<&str>) -> Vec<PaletteRow> {
    let folded = fold(text);
    let words: Vec<&str> = folded.split(js_space).filter(|w| !w.is_empty()).collect();
    let mut rows: Vec<(u8, usize, PaletteRow)> = Vec::new();
    for (at, prompt) in items.iter().enumerate() {
        let title = fold(&prompt.title);
        let body = fold(&prompt.body);
        if !words.iter().all(|w| title.contains(w) || body.contains(w)) {
            continue;
        }
        let in_title = words.iter().all(|w| title.contains(w));
        let scoped = prompt.scope != SCOPE_ALL;
        let local = scoped && scope_matches(&prompt.scope, cwd);
        let other = scoped && !local;
        let hint = if scoped { format!("{}: {}", base_name(&prompt.scope), first_line(&prompt.body, 70)) } else { first_line(&prompt.body, 90) };
        let score = if in_title { 0 } else { 4 } + if local { 0 } else if other { 2 } else { 1 };
        rows.push((score, at, PaletteRow { prompt: prompt.clone(), hint, local }));
    }
    rows.sort_by_key(|(score, at, _)| (*score, *at));
    rows.into_iter().map(|(_, _, r)| r).collect()
}
