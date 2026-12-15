use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const DIFF_OPTS_KEY: &str = "ccm.workspace.diffOpts";
pub const CONTEXTS: [u32; 3] = [3, 5, 10];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffLayout {
    Inline,
    Split,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffWhitespace {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "eol")]
    Eol,
    #[serde(rename = "all")]
    All,
    #[serde(rename = "all-blank")]
    AllBlank,
    #[serde(rename = "imports")]
    Imports,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffHighlight {
    Lines,
    Words,
    Split,
    Chars,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffOpts {
    pub layout: DiffLayout,
    pub collapse: bool,
    pub context: u32,
    pub whitespace: DiffWhitespace,
    pub highlight: DiffHighlight,
    pub align: bool,
    pub sync: bool,
}

fn whitespace_of(s: &str) -> Option<DiffWhitespace> {
    serde_json::from_value(Value::String(s.to_string())).ok()
}

fn highlight_of(s: &str) -> Option<DiffHighlight> {
    serde_json::from_value(Value::String(s.to_string())).ok()
}

pub fn read_diff_opts(stored: Option<&str>, old_layout: Option<&str>) -> DiffOpts {
    let base = DiffOpts {
        layout: if old_layout == Some("split") { DiffLayout::Split } else { DiffLayout::Inline },
        collapse: true,
        context: 3,
        whitespace: DiffWhitespace::None,
        highlight: DiffHighlight::Words,
        align: false,
        sync: true,
    };
    let Ok(Value::Object(raw)) = serde_json::from_str::<Value>(stored.unwrap_or("null")) else { return base };
    let flag = |k: &str, d: bool| raw.get(k).and_then(Value::as_bool).unwrap_or(d);
    let layout = match raw.get("layout").and_then(Value::as_str) {
        Some("split") => DiffLayout::Split,
        Some("inline") => DiffLayout::Inline,
        _ => base.layout,
    };
    let context = raw
        .get("context")
        .and_then(Value::as_f64)
        .and_then(|c| CONTEXTS.iter().find(|x| f64::from(**x) == c).copied())
        .unwrap_or(base.context);
    let highlight = match raw.get("highlight").and_then(Value::as_str).and_then(highlight_of) {
        Some(h) => h,
        None if raw.get("words") == Some(&Value::Bool(false)) => DiffHighlight::Lines,
        None => base.highlight,
    };
    DiffOpts {
        layout,
        collapse: flag("collapse", base.collapse),
        context,
        whitespace: raw.get("whitespace").and_then(Value::as_str).and_then(whitespace_of).unwrap_or(base.whitespace),
        highlight,
        align: flag("align", base.align),
        sync: flag("sync", base.sync),
    }
}

pub fn write_diff_opts(o: &DiffOpts) -> String {
    serde_json::to_string(o).unwrap_or_default()
}
