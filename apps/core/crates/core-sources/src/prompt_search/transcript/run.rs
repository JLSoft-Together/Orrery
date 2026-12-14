use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use core_store::time::now_ms;
use core_transcript::codex::meta::read_session_meta;
use core_transcript::jsstr::{iso_of_ms, js_slice};
use serde_json::{json, Value};

use super::extract::{Hit, Scanner};
use super::files::{list_files, TsFile};
use super::lines::each_line;
use super::{TsAgent, TS_BUDGET_MS, TS_MAX_HITS, TS_MAX_SESSIONS, TS_PROGRESS_MS};
use crate::mask::mask_secrets;
use crate::prompt_search::searcher::{clean_title, is_session_id};
use crate::prompt_search::text::prompt_search_terms;
use crate::resources::sampler::{home_dir, host_platform};

pub struct TsRequest {
    pub search_id: String,
    pub query: String,
}

pub struct TsDeps {
    pub now: Option<Box<dyn Fn() -> f64 + Send + Sync>>,
    pub home: String,
    pub platform: &'static str,
    pub budget_ms: f64,
    pub progress_ms: f64,
}

impl Default for TsDeps {
    fn default() -> Self {
        Self { now: None, home: home_dir(), platform: host_platform(), budget_ms: TS_BUDGET_MS, progress_ms: TS_PROGRESS_MS }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionHits {
    pub agent: TsAgent,
    pub session_id: String,
    pub cwd: String,
    pub title: Option<String>,
    pub mtime_ms: f64,
    pub hits: Vec<Hit>,
}

struct Run {
    search_id: String,
    cancelled: AtomicBool,
}

pub struct TranscriptSearcher {
    claude_projects: PathBuf,
    codex_sessions: Option<PathBuf>,
    deps: TsDeps,
    running: Mutex<HashMap<u64, Arc<Run>>>,
}

pub fn scan_file(f: &TsFile, terms: &[String], mask: &dyn Fn(&str) -> String, stop: &dyn Fn() -> bool) -> Option<SessionHits> {
    let mut sc = Scanner::new(f.agent, terms, mask);
    each_line(&f.file, stop, &mut |off, line| sc.feed(off, line)).ok()?;
    if sc.hits.is_empty() {
        return None;
    }
    let session_id = sc.session_id.clone().filter(|id| is_session_id(id)).or_else(|| f.session_id.clone())?;
    let mut cwd = sc.cwd.clone();
    if cwd.is_none() && f.agent == TsAgent::Codex {
        cwd = read_session_meta(&f.file).and_then(|m| m.cwd).filter(|c| !c.is_empty());
    }
    let title = sc.title.as_deref().map(|t| js_slice(&mask(&clean_title(t)), 120).to_owned()).filter(|t| !t.is_empty());
    Some(SessionHits { agent: f.agent, session_id, cwd: cwd?, title, mtime_ms: f.mtime_ms, hits: std::mem::take(&mut sc.hits) })
}

fn session_json(s: &SessionHits) -> Value {
    let hits: Vec<Value> = s.hits.iter().map(|h| json!({"turn": h.turn, "kind": h.kind.as_str(), "lines": h.lines})).collect();
    let mut v = json!({"agent": s.agent.as_str(), "sessionId": s.session_id, "cwd": s.cwd, "lastAt": iso_of_ms(s.mtime_ms).unwrap_or_default(), "hits": hits});
    if let Some(t) = &s.title {
        v["title"] = json!(t);
    }
    v
}

impl TranscriptSearcher {
    pub fn new(claude_projects: impl Into<PathBuf>, codex_sessions: Option<PathBuf>, deps: TsDeps) -> Self {
        Self { claude_projects: claude_projects.into(), codex_sessions, deps, running: Mutex::new(HashMap::new()) }
    }

    fn now(&self) -> f64 {
        self.deps.now.as_ref().map_or_else(|| now_ms() as f64, |f| f())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Arc<Run>>> {
        self.running.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn start(&self, client: u64, req: &TsRequest, reply: &mut dyn FnMut(Value)) -> &'static str {
        self.cancel(client, None);
        let run = Arc::new(Run { search_id: req.search_id.clone(), cancelled: AtomicBool::new(false) });
        self.lock().insert(client, run.clone());
        let terms = prompt_search_terms(&req.query);
        let deadline = self.now() + self.deps.budget_ms;
        let home = self.deps.home.clone();
        let platform = self.deps.platform;
        let mask = move |t: &str| mask_secrets(t, &home, platform);
        let cancelled = || run.cancelled.load(Ordering::SeqCst);
        let late = || self.now() >= deadline;
        let stop = || cancelled() || late();
        let (mut files_done, mut files_total, mut sessions, mut hits) = (0u64, 0u64, 0usize, 0usize);
        let mut state = "done";
        let mut pending: Vec<Value> = Vec::new();
        let mut sent_at = f64::NEG_INFINITY;
        let search_id = req.search_id.clone();
        let progress_ms = self.deps.progress_ms;
        let mut flush = |force: bool, done: u64, total: u64, pending: &mut Vec<Value>, now: f64| {
            if !force && (pending.is_empty() || now - sent_at < progress_ms) {
                return;
            }
            sent_at = now;
            reply(json!({"type": "transcriptSearch.progress", "payload": {"searchId": search_id, "filesDone": done, "filesTotal": total, "sessions": std::mem::take(pending)}}));
        };
        'work: {
            if terms.is_empty() {
                state = "failed";
                break 'work;
            }
            let files = list_files(&self.claude_projects, self.codex_sessions.as_deref());
            files_total = files.len() as u64;
            for f in &files {
                if stop() {
                    break;
                }
                let found = scan_file(f, &terms, &mask, &stop);
                files_done += 1;
                if cancelled() {
                    break;
                }
                if let Some(mut s) = found {
                    s.hits.truncate(TS_MAX_HITS - hits);
                    hits += s.hits.len();
                    sessions += 1;
                    pending.push(session_json(&s));
                    if sessions >= TS_MAX_SESSIONS || hits >= TS_MAX_HITS {
                        state = "capped";
                        break;
                    }
                }
                flush(false, files_done, files_total, &mut pending, self.now());
            }
            if cancelled() {
                state = "cancelled";
            } else if state == "done" && (files_done < files_total || late()) {
                state = "timeout";
            }
        }
        if state != "cancelled" && (!pending.is_empty() || files_total > 0) {
            flush(true, files_done, files_total, &mut pending, self.now());
        }
        {
            let mut running = self.lock();
            if running.get(&client).is_some_and(|r| Arc::ptr_eq(r, &run)) {
                running.remove(&client);
            }
        }
        reply(json!({"type": "transcriptSearch.done", "payload": {"searchId": req.search_id, "state": state, "filesDone": files_done, "filesTotal": files_total, "sessions": sessions, "hits": hits}}));
        state
    }

    pub fn cancel(&self, client: u64, search_id: Option<&str>) {
        let mut running = self.lock();
        let Some(run) = running.get(&client) else { return };
        if search_id.is_some_and(|s| run.search_id != s) {
            return;
        }
        run.cancelled.store(true, Ordering::SeqCst);
        running.remove(&client);
    }

    pub fn drop_client(&self, client: u64) {
        self.cancel(client, None);
    }
}
