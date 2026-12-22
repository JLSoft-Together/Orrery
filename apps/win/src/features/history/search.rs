use crate::vm::commands::CoreCommand;
use serde_json::Value;
use std::time::Duration;

pub const QUERY_MAX: usize = 200;
pub const RANGES: [u32; 4] = [7, 30, 90, 0];
pub const DEBOUNCE: Duration = Duration::from_millis(400);
pub const DEADLINE: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    Running,
    Done,
    Capped,
    Cancelled,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hit {
    pub session_id: String,
    pub cwd: String,
    pub cwd_exists: bool,
    pub title: Option<String>,
    pub branch: Option<String>,
    pub last_at: String,
    pub matches: u64,
    pub snippets: Vec<String>,
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned)
}

impl Hit {
    fn parse(v: &Value) -> Option<Hit> {
        Some(Hit {
            session_id: text(v, "sessionId")?,
            cwd: text(v, "cwd").unwrap_or_default(),
            cwd_exists: v.get("cwdExists").and_then(Value::as_bool).unwrap_or(false),
            title: text(v, "title"),
            branch: text(v, "gitBranch"),
            last_at: text(v, "lastAt").unwrap_or_default(),
            matches: v.get("matches").and_then(Value::as_u64).unwrap_or(0),
            snippets: v.get("snippets").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect(),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub query: String,
    pub days: u32,
    pub id: Option<String>,
    pub phase: Phase,
    pub hits: Vec<Hit>,
    pub files_done: u64,
    pub files_total: u64,
    pub beats: u64,
    seed: u64,
    count: u64,
}

impl Search {
    pub fn new(seed: u64) -> Search {
        Search { query: String::new(), days: 30, id: None, phase: Phase::Idle, hits: Vec::new(), files_done: 0, files_total: 0, beats: 0, seed, count: 0 }
    }

    fn trimmed(&self) -> String {
        let mut units = 0;
        self.query.trim().chars().take_while(|c| { units += c.len_utf16(); units <= QUERY_MAX }).collect()
    }

    pub fn can_run(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub fn running(&self) -> bool {
        self.phase == Phase::Running
    }

    pub fn terms(&self) -> Vec<String> {
        self.trimmed().split_whitespace().map(str::to_lowercase).collect()
    }

    pub fn start(&mut self) -> Vec<CoreCommand> {
        let query = self.trimmed();
        if query.is_empty() {
            return self.clear();
        }
        let mut out = self.cancel_running();
        self.count += 1;
        let id = format!("win-{:x}-{}", self.seed, self.count);
        self.id = Some(id.clone());
        self.phase = Phase::Running;
        self.reset_results();
        out.push(CoreCommand::PromptSearchStart { id, query, days: self.days });
        out
    }

    fn reset_results(&mut self) {
        self.hits.clear();
        self.files_done = 0;
        self.files_total = 0;
        self.beats += 1;
    }

    fn cancel_running(&mut self) -> Vec<CoreCommand> {
        match self.id.clone().filter(|_| self.running()) {
            Some(id) => vec![CoreCommand::PromptSearchCancel { id }],
            None => Vec::new(),
        }
    }

    pub fn cancel(&mut self) -> Vec<CoreCommand> {
        let out = self.cancel_running();
        if !out.is_empty() {
            self.phase = Phase::Cancelled;
        }
        out
    }

    pub fn clear(&mut self) -> Vec<CoreCommand> {
        let out = self.cancel_running();
        self.id = None;
        self.phase = Phase::Idle;
        self.reset_results();
        out
    }

    pub fn fail(&mut self) -> Vec<CoreCommand> {
        let out = self.cancel_running();
        if self.running() {
            self.phase = Phase::Failed;
        }
        out
    }

    pub fn expire(&mut self, beats: u64) -> Vec<CoreCommand> {
        if self.beats == beats { self.fail() } else { Vec::new() }
    }

    pub fn apply(&mut self, v: &Value) -> bool {
        let id = v.get("searchId").and_then(Value::as_str);
        if id.is_none() || id != self.id.as_deref() || !matches!(self.phase, Phase::Running | Phase::Done | Phase::Capped) {
            return false;
        }
        let hits: Vec<Hit> = v.get("hits").and_then(Value::as_array).into_iter().flatten().filter_map(Hit::parse).collect();
        let done = v.get("filesDone").and_then(Value::as_u64).unwrap_or(0);
        let total = v.get("filesTotal").and_then(Value::as_u64).unwrap_or(0);
        let phase = match v.get("state").and_then(Value::as_str) {
            Some("done") => Phase::Done,
            Some("capped") => Phase::Capped,
            Some("cancelled") => Phase::Cancelled,
            Some("failed") => Phase::Failed,
            _ => Phase::Running,
        };
        if hits == self.hits && done == self.files_done && total == self.files_total && phase == self.phase {
            return false;
        }
        self.hits = hits;
        self.files_done = done;
        self.files_total = total;
        self.phase = phase;
        self.beats += 1;
        true
    }

    pub fn progress(&self) -> f32 {
        if self.files_total > 0 { (self.files_done as f32 / self.files_total as f32).min(1.0) } else { 0.0 }
    }
}

const LEAD: usize = 24;

fn lower_same_len(c: char) -> char {
    let mut it = c.to_lowercase();
    match (it.next(), it.next()) {
        (Some(l), None) if l.len_utf8() == c.len_utf8() => l,
        _ => c,
    }
}

pub fn excerpt(snippet: &str, terms: &[String]) -> (String, Vec<std::ops::Range<usize>>) {
    let line: String = snippet.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let low: String = line.chars().map(lower_same_len).collect();
    let first = terms.iter().filter(|t| !t.is_empty()).filter_map(|t| low.find(t.as_str())).min().unwrap_or(0);
    let cut = line[..first].char_indices().rev().nth(LEAD - 1).map_or(0, |(i, _)| i);
    let prefix = if cut > 0 { "\u{2026}" } else { "" };
    let out = format!("{prefix}{}", &line[cut..]);
    let low = &low[cut..];
    let mut marks: Vec<std::ops::Range<usize>> = terms
        .iter()
        .filter(|t| !t.is_empty())
        .flat_map(|t| low.match_indices(t.as_str()).map(|(i, m)| i + prefix.len()..i + prefix.len() + m.len()))
        .collect();
    marks.sort_by_key(|r| (r.start, r.end));
    let mut merged: Vec<std::ops::Range<usize>> = Vec::new();
    for r in marks {
        match merged.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => merged.push(r),
        }
    }
    (out, merged)
}

#[cfg(test)]
mod tests;
