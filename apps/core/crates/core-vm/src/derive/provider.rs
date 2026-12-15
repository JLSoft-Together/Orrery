use std::collections::BTreeMap;

use core_store::model::Provider;
use core_store::store::context_used_pct;
use serde::Deserialize;

use crate::entities::parse_ms;

pub const CONTEXT_WINDOW_1M: f64 = 1_000_000.0;
pub const CODEX_MODES: [&str; 5] = ["exec", "tui", "plugin", "subagent", "app-server"];
const FAMILIES: [&str; 4] = ["opus", "sonnet", "haiku", "fable"];
const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase())
}

fn strip_suffix_brackets(id: &str) -> &str {
    match (id.ends_with(']'), id.find('[')) {
        (true, Some(i)) => &id[..i],
        _ => id,
    }
}

pub fn model_label(id: Option<&str>, context_window: Option<f64>, names: &BTreeMap<String, String>) -> Option<String> {
    let id = id.filter(|i| !i.is_empty())?;
    let bare = strip_suffix_brackets(id);
    let parts: Vec<&str> = bare.split('-').filter(|p| *p != "claude" && !(p.len() == 8 && p.bytes().all(|b| b.is_ascii_digit()))).collect();
    let family = parts.iter().find(|p| FAMILIES.iter().any(|f| f.eq_ignore_ascii_case(p)));
    let version: Vec<&str> = parts.iter().copied().filter(|p| (1..=2).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit())).collect();
    let base = match names.get(bare) {
        Some(n) => n.clone(),
        None => match family {
            Some(f) if version.is_empty() => cap(f),
            Some(f) => format!("{} {}", cap(f), version.join(".")),
            None => id.to_string(),
        },
    };
    Some(if context_window.is_some_and(|w| w >= CONTEXT_WINDOW_1M) { format!("{base}, 1M") } else { base })
}

pub fn effort_label(effort: Option<&str>, t: &dyn Fn(&str) -> String) -> Option<String> {
    let e = effort.filter(|e| !e.is_empty())?;
    Some(if EFFORTS.contains(&e) { t(&format!("effort.{e}")) } else { e.to_string() })
}

pub fn is_codex(p: Option<Provider>) -> bool {
    p == Some(Provider::Codex)
}

pub fn is_deepseek(p: Option<Provider>) -> bool {
    p == Some(Provider::Deepseek)
}

pub fn badge_of(p: Option<Provider>) -> Option<Provider> {
    matches!(p, Some(Provider::Codex | Provider::Deepseek)).then_some(p).flatten()
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ContextSource {
    pub provider: Option<Provider>,
    pub context_pct: Option<f64>,
    pub context_tokens: Option<f64>,
    pub context_window: Option<f64>,
}

pub fn context_pct_of(a: &ContextSource) -> Option<f64> {
    if a.context_pct.is_some() {
        return a.context_pct;
    }
    let tokens = a.context_tokens?;
    let window = a.context_window.filter(|w| *w != 0.0)?;
    Some(if is_codex(a.provider) { if window > 0.0 { (tokens / window * 100.0).min(100.0) } else { 0.0 } } else { context_used_pct(tokens, window) })
}

pub fn codex_mode(value: Option<&str>) -> Option<&'static str> {
    CODEX_MODES.iter().find(|m| Some(**m) == value).copied()
}

pub fn quiet_for(status_working: bool, last_activity_at: Option<&str>, now_ms: f64, threshold_min: f64) -> Option<f64> {
    if threshold_min <= 0.0 || !status_working {
        return None;
    }
    let last = last_activity_at.map_or(f64::NAN, parse_ms);
    if !last.is_finite() {
        return None;
    }
    let quiet = now_ms - last;
    (quiet >= threshold_min * 60_000.0).then_some(quiet)
}
