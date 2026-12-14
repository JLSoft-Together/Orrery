use super::base::{Entry, Tg};
use super::brief::{brief_html, ended_by_project, hourly_due, morning_due, night_since, pane_counts, signature, active, BriefRow};
use super::html::{cell, cell_t, markup, Row};
use super::inbound::{has_terminal, pane_terminal, Say};
use super::message::TgMessage;
use super::shape::Route;
use super::text_board::{hourly_head, night_head, tb};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

const BRIEF_CHECK_MS: i64 = 5 * 60_000;
const LIST_MAX: usize = 8;

type PaneCache = HashMap<String, Option<Vec<Value>>>;

fn sig_hash(s: &str) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    format!("{:016x}", h.finish())
}

impl Tg {
    pub fn chat_routes(&self, chat: &str) -> Vec<Route> {
        let st = self.lock();
        let mut out: Vec<Route> = Vec::new();
        for r in st.data.routes.iter().filter(|r| r.chat_id == chat) {
            if !out.iter().any(|o| o.project == r.project) {
                out.push(r.clone());
            }
        }
        out
    }

    pub fn status_panes(&self, project: &str) -> Option<Vec<Value>> {
        let res = self.ask(Tg::req("status", project));
        (res["ok"] == true && res["action"] == "status").then(|| res["panes"].as_array().cloned().unwrap_or_default())
    }

    fn read_history(&self) -> Value {
        let Some(dir) = self.deps.file.as_deref().and_then(|f| f.parent()) else { return Value::Null };
        std::fs::read_to_string(dir.join("history.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)
    }

    fn brief_rows(&self, routes: &[Route], history: &Value, since: i64, now: i64, cache: &mut PaneCache) -> Vec<BriefRow> {
        let mut all: Vec<String> = Vec::new();
        for r in &self.lock().data.routes {
            if !all.contains(&r.project) {
                all.push(r.project.clone());
            }
        }
        let ended = ended_by_project(history, &all, since, now);
        routes
            .iter()
            .map(|r| {
                let panes = cache.entry(r.project.clone()).or_insert_with(|| self.status_panes(&r.project)).clone();
                let (working, waiting) = match panes.as_deref() {
                    Some(p) => {
                        let (a, b) = pane_counts(p);
                        (Some(a), Some(b))
                    }
                    None => (None, None),
                };
                BriefRow { project: r.project.clone(), label: r.label.clone(), ended: super::jsx::js_get(&ended, &r.project).cloned().unwrap_or_default(), working, waiting }
            })
            .collect()
    }

    fn since_label(&self, since: i64, now: i64) -> String {
        let a = self.local(since);
        if self.day_key(since) == self.day_key(now) {
            a.hhmm()
        } else {
            format!("{:02}/{:02} {}", a.d, a.mo, a.hhmm())
        }
    }

    fn brief_keys(&self, chat: &str, thread: Option<i64>) -> Value {
        let k = |kind: &str| self.add_action(Entry { kind: kind.into(), chat_id: chat.into(), thread_id: thread, ..Entry::default() });
        markup(self.vi(), &[vec![cell("dp", &k("dp")), cell("wq", &k("wq"))]])
    }

    fn save_brief(&self, f: impl FnOnce(&mut super::shape::Shape)) {
        let mut st = self.lock();
        f(&mut st.data);
        Tg::save_st(&self.deps, &st);
    }

    pub fn brief_reply(self: &Arc<Self>, msg: &TgMessage) {
        let vi = self.vi();
        let routes = self.chat_routes(&msg.chat_id);
        if routes.is_empty() {
            self.reply(msg, tb(vi, "noProjects"), None);
            return;
        }
        let now = self.now();
        let since = night_since(self.lock().data.brief_mark, now);
        let rows = self.brief_rows(&routes, &self.read_history(), since, now, &mut HashMap::new());
        let html = brief_html(vi, &night_head(vi, &self.since_label(since, now)), &rows);
        let keys = self.brief_keys(&msg.chat_id, msg.thread_id);
        if self.reply(msg, &html, Some(keys)).is_some() {
            self.save_brief(|d| d.brief_mark = Some(now));
        }
    }

    pub fn brief_tick(self: &Arc<Self>) {
        let now = self.now();
        let (morning, hours, mark, sent_day, at, sig) = {
            let mut st = self.lock();
            if st.brief_busy || !st.data.enabled || now - st.brief_checked < BRIEF_CHECK_MS {
                return;
            }
            let b = &st.data.brief;
            let v = (b["morning"] == true, b["hours"].as_i64().unwrap_or(0), st.data.brief_mark, st.data.brief_day.clone(), st.data.brief_at, st.data.brief_sig.clone());
            if !v.0 && v.1 == 0 {
                return;
            }
            st.brief_busy = true;
            v
        };
        let quiet = self.quiet_now();
        let day = self.day_key(now);
        let do_morning = morning_due(morning, self.local(now).minute_of_day(), &day, sent_day.as_deref(), quiet);
        let do_hourly = hourly_due(hours, at, now, quiet);
        if (do_morning || do_hourly) && self.token().is_some() {
            self.lock().brief_checked = now;
            self.brief_send(now, &day, do_morning, hours, mark, at, sig);
        }
        self.lock().brief_busy = false;
    }

    #[allow(clippy::too_many_arguments)]
    fn brief_send(self: &Arc<Self>, now: i64, day: &str, morning: bool, hours: i64, mark: Option<i64>, at: Option<i64>, sig: Option<String>) {
        let vi = self.vi();
        let history = self.read_history();
        let mut cache = PaneCache::new();
        let mut chats: Vec<String> = Vec::new();
        for r in &self.lock().data.routes {
            if !chats.contains(&r.chat_id) {
                chats.push(r.chat_id.clone());
            }
        }
        let since = if morning { night_since(mark, now) } else { at.unwrap_or(now - hours * 3_600_000) };
        let per_chat: Vec<(String, Vec<BriefRow>)> = chats.iter().map(|c| (c.clone(), self.brief_rows(&self.chat_routes(c), &history, since, now, &mut cache))).collect();
        let all: Vec<BriefRow> = per_chat.iter().flat_map(|(_, r)| r.clone()).collect();
        let next_sig = sig_hash(&signature(&all));
        if !morning && sig.as_deref() == Some(next_sig.as_str()) {
            return;
        }
        let from = self.since_label(since, now);
        let head = if morning { night_head(vi, &from) } else { hourly_head(vi, &from) };
        for (chat, rows) in &per_chat {
            if !rows.iter().any(active) || self.hold_left(chat) > 0 || !self.take(chat) {
                continue;
            }
            let mut extra = Map::new();
            extra.insert("reply_markup".into(), self.brief_keys(chat, None));
            self.post(chat, None, &brief_html(vi, &head, rows), extra);
        }
        let day = day.to_string();
        self.save_brief(|d| {
            if morning {
                d.brief_day = Some(day);
                d.brief_mark = Some(now);
            }
            if hours > 0 {
                d.brief_at = Some(now);
                d.brief_sig = Some(next_sig);
            }
        });
    }

    pub fn pane_list(self: &Arc<Self>, id: &str, kind: &str, entry: &Entry) {
        let vi = self.vi();
        self.answer(id, None);
        let mut rows: Vec<Row> = Vec::new();
        for r in self.chat_routes(&entry.chat_id) {
            let Some(panes) = self.status_panes(&r.project) else { continue };
            for p in panes.iter().filter(|p| has_terminal(p) && (p["status"] == "waiting" || (kind == "dp" && p["status"] == "working"))) {
                if rows.len() >= LIST_MAX {
                    break;
                }
                let name = self.deps.masker.clean(p["name"].as_str().unwrap_or(""));
                let mut shown = p.clone();
                shown["name"] = json!(name);
                let e = Entry { kind: "fc".into(), terminal_id: pane_terminal(p).unwrap_or_default(), project: r.project.clone(), cwd: r.project.clone(), name, chat_id: entry.chat_id.clone(), thread_id: entry.thread_id, ..Entry::default() };
                let text = format!("{}: {}", r.label, self.pane_label(&shown, vi));
                rows.push(vec![cell_t("fc", &self.add_action(e), &text)]);
            }
        }
        let to = Say::Post(entry.chat_id.clone(), entry.thread_id);
        let (head, none) = if kind == "dp" { ("openHead", "openNone") } else { ("waitHead", "waitNone") };
        if rows.is_empty() {
            self.say(&to, tb(vi, none), None);
            return;
        }
        self.say(&to, tb(vi, head), Some(markup(vi, &rows)));
    }
}
