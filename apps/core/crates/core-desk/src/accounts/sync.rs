use std::io;
use std::path::Path;
use std::time::SystemTime;

use regex::Regex;

#[path = "sync_json.rs"]
mod sync_json;
#[path = "sync_merge.rs"]
mod sync_merge;
#[cfg(test)]
#[path = "sync_tests.rs"]
mod sync_tests;
#[path = "sync_toml.rs"]
mod sync_toml;

use sync_json::JsonDoc;
use sync_merge::{first_sync, merge, Op, Plan, Snapshot};
use sync_toml::TomlDoc;

pub const CLAUDE_JSON_EXCLUDE_KEYS: &[&str] = &[
    "oauthAccount",
    "userID",
    "anonymousId",
    "machineID",
    "claudeCodeFirstTokenDate",
    "firstStartTime",
    "managedSettingsNoticeSeenOrg",
    "penguinModeOrgEnabled",
    "claudeAiMcpEverConnected",
    "mcpNeedsAuthNoticed",
    "feedbackSurveyState",
    "fable51OrgPickMoveDone",
    "remoteControlUpsellSeenCount",
];
pub const CLAUDE_JSON_EXCLUDE_PATTERN: &str = r"(?i)cache|statsig|growthbook|subscription|eligib|grove|overage|passes|clientdata|modelaccess|orgmodeldefault|additionalmodel|autocompactwindows";
pub const CLAUDE_JSON_NESTED: &[&str] = &["projects", "mcpServers"];
pub const CODEX_TOML_NESTED: &[&str] = &["projects"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncKind {
    Json,
    Toml,
}

#[derive(Clone, Debug, Default)]
pub struct SyncRules {
    pub exclude_keys: Vec<String>,
    pub exclude_patterns: Vec<Regex>,
    pub nested_maps: Vec<String>,
}

fn owned(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

impl SyncRules {
    pub fn claude_json() -> Self {
        SyncRules {
            exclude_keys: owned(CLAUDE_JSON_EXCLUDE_KEYS),
            exclude_patterns: Regex::new(CLAUDE_JSON_EXCLUDE_PATTERN)
                .into_iter()
                .collect(),
            nested_maps: owned(CLAUDE_JSON_NESTED),
        }
    }

    pub fn codex_toml() -> Self {
        SyncRules {
            nested_maps: owned(CODEX_TOML_NESTED),
            ..SyncRules::default()
        }
    }

    pub fn is_excluded(&self, key: &str) -> bool {
        self.exclude_keys.iter().any(|k| k == key)
            || self.exclude_patterns.iter().any(|r| r.is_match(key))
    }

    pub fn is_nested(&self, key: &str) -> bool {
        self.nested_maps.iter().any(|k| k == key)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SyncOutcome {
    pub wrote_d: bool,
    pub wrote_h: bool,
    pub wrote_base: bool,
    pub base_reset: bool,
    pub conflicts: Vec<String>,
    pub skipped_reason: Option<String>,
}

impl SyncOutcome {
    fn skipped(reason: impl Into<String>) -> Self {
        SyncOutcome {
            skipped_reason: Some(reason.into()),
            ..SyncOutcome::default()
        }
    }
}

pub(crate) trait SyncDoc: Clone + Sized {
    fn parse(text: &str) -> Result<Self, String>;
    fn empty() -> Self;
    fn has_duplicate_keys(_text: &str, _rules: &SyncRules) -> bool {
        false
    }
    fn snapshot(&self, rules: &SyncRules) -> Snapshot;
    fn apply(&mut self, ops: &[Op], src: &Self);
    fn strip_excluded(&mut self, rules: &SyncRules);
    fn render(&self, indent: &str) -> String;
}

#[derive(Clone, Debug)]
struct Format {
    bom: bool,
    crlf: bool,
    trailing_nl: bool,
    indent: String,
}

impl Default for Format {
    fn default() -> Self {
        Format {
            bom: false,
            crlf: false,
            trailing_nl: true,
            indent: "  ".into(),
        }
    }
}

fn detect_indent(text: &str) -> String {
    text.split('\n')
        .skip(1)
        .find_map(|line| {
            let line = line.trim_end_matches('\r');
            let body = line.trim_start_matches([' ', '\t']);
            (!body.is_empty() && body.len() < line.len())
                .then(|| line[..line.len() - body.len()].to_string())
        })
        .unwrap_or_else(|| "  ".into())
}

impl Format {
    fn finish(&self, body: &str) -> String {
        let mut out = body.trim_end_matches(['\r', '\n']).replace("\r\n", "\n");
        if self.trailing_nl {
            out.push('\n');
        }
        if self.crlf {
            out = out.replace('\n', "\r\n");
        }
        if self.bom {
            out.insert(0, '\u{feff}');
        }
        out
    }
}

struct SideFile {
    text: Option<String>,
    mtime: Option<SystemTime>,
    format: Format,
}

fn mtime_of(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn read_side(path: &Path) -> io::Result<Result<SideFile, ()>> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(Ok(SideFile {
                text: None,
                mtime: None,
                format: Format::default(),
            }))
        }
        Err(e) => return Err(e),
    };
    let mtime = mtime_of(path);
    let Ok(raw) = String::from_utf8(bytes) else {
        return Ok(Err(()));
    };
    let bom = raw.starts_with('\u{feff}');
    let text = raw.trim_start_matches('\u{feff}').to_string();
    let format = Format {
        bom,
        crlf: text.contains("\r\n"),
        trailing_nl: text.ends_with('\n'),
        indent: detect_indent(&text),
    };
    let text = (!text.trim().is_empty()).then_some(text);
    Ok(Ok(SideFile {
        text,
        mtime,
        format,
    }))
}

pub fn sync_file(
    kind: SyncKind,
    d_path: &Path,
    h_path: &Path,
    base_path: &Path,
    rules: &SyncRules,
) -> io::Result<SyncOutcome> {
    sync_file_with(kind, d_path, h_path, base_path, rules, &mut || {})
}

pub(crate) fn sync_file_with(
    kind: SyncKind,
    d_path: &Path,
    h_path: &Path,
    base_path: &Path,
    rules: &SyncRules,
    before_write: &mut dyn FnMut(),
) -> io::Result<SyncOutcome> {
    let paths = Paths {
        d: d_path,
        h: h_path,
        base: base_path,
    };
    match kind {
        SyncKind::Json => run::<JsonDoc>(paths, rules, before_write),
        SyncKind::Toml => run::<TomlDoc>(paths, rules, before_write),
    }
}

struct Paths<'a> {
    d: &'a Path,
    h: &'a Path,
    base: &'a Path,
}

fn parse_opt<T: SyncDoc>(text: &Option<String>) -> Result<Option<T>, ()> {
    match text {
        None => Ok(None),
        Some(t) => T::parse(t).map(Some).map_err(|_| ()),
    }
}

fn run<T: SyncDoc>(
    p: Paths,
    rules: &SyncRules,
    before_write: &mut dyn FnMut(),
) -> io::Result<SyncOutcome> {
    let Ok(d) = read_side(p.d)? else {
        return Ok(SyncOutcome::skipped("parse_error:d"));
    };
    let Ok(h) = read_side(p.h)? else {
        return Ok(SyncOutcome::skipped("parse_error:h"));
    };
    if d.text.is_none() && h.text.is_none() {
        return Ok(SyncOutcome::default());
    }
    for side in [&d, &h] {
        if side
            .text
            .as_deref()
            .is_some_and(|t| T::has_duplicate_keys(t, rules))
        {
            return Ok(SyncOutcome::skipped("duplicate_keys"));
        }
    }
    let Ok(d_doc) = parse_opt::<T>(&d.text) else {
        return Ok(SyncOutcome::skipped("parse_error:d"));
    };
    let Ok(h_doc) = parse_opt::<T>(&h.text) else {
        return Ok(SyncOutcome::skipped("parse_error:h"));
    };
    let base_raw = match std::fs::read(p.base) {
        Ok(b) => Some(b),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let base_doc = base_raw
        .as_deref()
        .and_then(|b| std::str::from_utf8(b).ok())
        .and_then(|t| T::parse(t.trim_start_matches('\u{feff}')).ok());
    let mut out = SyncOutcome {
        base_reset: base_raw.is_some() && base_doc.is_none(),
        ..SyncOutcome::default()
    };

    let fallback = || base_doc.clone().unwrap_or_else(T::empty);
    let d_src = d_doc.clone().unwrap_or_else(fallback);
    let h_src = h_doc.clone().unwrap_or_else(fallback);
    let (ds, hs) = (d_src.snapshot(rules), h_src.snapshot(rules));
    let plan: Plan = match &base_doc {
        Some(b) => merge(&b.snapshot(rules), &ds, &hs, d.mtime >= h.mtime),
        None if d_doc.is_some() => first_sync(&ds, &hs),
        None => first_sync(&hs, &ds).swapped(),
    };
    out.conflicts = plan.conflicts.clone();

    let mut new_d = d_src.clone();
    new_d.apply(&plan.to_d, &h_src);
    let mut new_h = h_src.clone();
    new_h.apply(&plan.to_h, &d_src);
    let write_d = !plan.to_d.is_empty();
    let write_h = !plan.to_h.is_empty();

    let d_fmt = if d.text.is_some() {
        d.format.clone()
    } else {
        h.format.clone()
    };
    let h_fmt = if h.text.is_some() {
        h.format.clone()
    } else {
        d.format.clone()
    };
    let d_text = d_fmt.finish(&new_d.render(&d_fmt.indent));
    let h_text = h_fmt.finish(&new_h.render(&h_fmt.indent));
    let mut base_new = if d.text.is_some() || write_d {
        new_d.clone()
    } else {
        new_h.clone()
    };
    base_new.strip_excluded(rules);
    let base_text = base_new.render("  ");

    before_write();
    if mtime_of(p.d) != d.mtime || mtime_of(p.h) != h.mtime {
        return Ok(SyncOutcome::skipped("changed_during_sync"));
    }
    for (go, path, text, side) in [(write_d, p.d, &d_text, "d"), (write_h, p.h, &h_text, "h")] {
        if !go {
            continue;
        }
        if !write_verified::<T>(path, text) {
            out.skipped_reason = Some(format!("write_failed:{side}"));
            return Ok(out);
        }
        match side {
            "d" => out.wrote_d = true,
            _ => out.wrote_h = true,
        }
    }
    if base_raw.as_deref() != Some(base_text.as_bytes()) {
        if !write_verified::<T>(p.base, &base_text) {
            out.skipped_reason = Some("write_failed:base".into());
            return Ok(out);
        }
        out.wrote_base = true;
    }
    Ok(out)
}

fn write_verified<T: SyncDoc>(path: &Path, text: &str) -> bool {
    if !crate::claude::write_atomic(path, text, false) {
        return false;
    }
    std::fs::read_to_string(path)
        .ok()
        .is_some_and(|t| T::parse(t.trim_start_matches('\u{feff}')).is_ok())
}
