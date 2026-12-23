use super::base::{Tg, EVENT};
use super::text::inbound;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::HashMap;

pub const TYPE_MAX: usize = 64 * 1024;
pub const PROMPT_MAX: usize = 8000;
const AGENT_PRESETS: [&str; 2] = ["claude", "codex"];
const TYPE_STATES: [&str; 2] = ["idle", "working"];

struct Notice {
    chat: String,
    thread: Option<i64>,
    sent: bool,
}

thread_local! {
    static NOTICE: RefCell<Option<Notice>> = const { RefCell::new(None) };
}

pub fn with_notice<T>(chat: &str, thread: Option<i64>, f: impl FnOnce() -> T) -> T {
    let prev = NOTICE.with(|n| n.replace(Some(Notice { chat: chat.to_string(), thread, sent: false })));
    let out = f();
    NOTICE.with(|n| *n.borrow_mut() = prev);
    out
}

fn notice_target() -> Option<(String, Option<i64>, bool)> {
    NOTICE.with(|n| {
        let mut n = n.borrow_mut();
        let t = n.as_mut()?;
        let first = !t.sent;
        t.sent = true;
        Some((t.chat.clone(), t.thread, first))
    })
}

fn is_control(c: char) -> bool {
    let n = c as u32;
    n <= 0x08 || n == 0x0b || n == 0x0c || (0x0e..=0x1f).contains(&n) || (0x7f..=0x9f).contains(&n)
}

pub fn clean_send(text: &str) -> String {
    text.chars().filter(|c| !is_control(*c)).collect()
}

pub fn clean_prompt(text: &str) -> String {
    let flat = text.replace("\r\n", "\n").replace('\r', "\n");
    let kept: String = flat.chars().filter(|c| { let n = *c as u32; !(n <= 0x08 || (0x0b..=0x1f).contains(&n) || (0x7f..=0x9f).contains(&n)) }).collect();
    kept.trim().chars().take(PROMPT_MAX).collect()
}

pub fn paste_data(text: &str) -> String {
    if text.starts_with('/') && !text.contains('\n') && !text.contains('\r') {
        return text.to_string();
    }
    let body = text.replace("\r\n", "\r").replace('\n', "\r");
    format!("\x1b[200~{body}\x1b[201~")
}

pub fn owns(dir: &str, project: &str, nested: &[String]) -> bool {
    use crate::util::is_inside_or_same as inside;
    !dir.is_empty() && inside(project, dir) && !nested.iter().any(|n| inside(project, n) && inside(n, dir))
}

pub fn unique_names(panes: &mut [Value]) {
    let mut total: HashMap<String, usize> = HashMap::new();
    for p in panes.iter() {
        *total.entry(p["name"].as_str().unwrap_or("").to_string()).or_default() += 1;
    }
    let mut seen: HashMap<String, usize> = HashMap::new();
    for p in panes.iter_mut() {
        let name = p["name"].as_str().unwrap_or("").to_string();
        if total.get(&name).copied().unwrap_or(0) < 2 {
            continue;
        }
        let n = seen.entry(name.clone()).or_default();
        *n += 1;
        p["name"] = json!(format!("{name} #{n}"));
    }
}

pub(super) fn agent_link(l: &Value) -> bool {
    AGENT_PRESETS.contains(&l["preset"].as_str().unwrap_or("")) && l["terminal"].is_string()
}

impl Tg {
    fn terminals(&self, links: &[&Value]) -> Option<HashMap<String, Value>> {
        let ids: Vec<&str> = links.iter().filter_map(|l| l["terminal"].as_str()).collect();
        let rows = (self.deps.host)("telegram.terminals", json!({ "ids": ids })).ok()?;
        Some(rows.as_array()?.iter().filter_map(|r| Some((r["id"].as_str()?.to_string(), r.clone()))).collect())
    }

    fn all_linked(&self, mine: &[&Value], project: &str, nested: &[String]) -> bool {
        let Ok(rows) = (self.deps.host)("telegram.ptys", json!({})) else { return false };
        let Some(rows) = rows.as_array() else { return false };
        rows.iter().all(|r| {
            let agent = AGENT_PRESETS.contains(&r["preset"].as_str().unwrap_or(""));
            let id = r["id"].as_str().unwrap_or("");
            !agent || !owns(r["cwd"].as_str().unwrap_or(""), project, nested) || (!id.is_empty() && mine.iter().any(|l| l["pane"].as_str() == Some(id)))
        })
    }

    fn pane_info(l: &Value, rows: &HashMap<String, Value>) -> Value {
        let terminal = l["terminal"].as_str().unwrap_or("");
        let row = rows.get(terminal);
        let mut m = json!({
            "name": l["name"].as_str().filter(|n| !n.is_empty()).map(str::to_string).unwrap_or_else(|| crate::util::basename(l["cwd"].as_str().unwrap_or(""))),
            "status": row.and_then(|r| r["status"].as_str()).unwrap_or("unknown"),
            "terminalId": terminal,
        });
        if let Some(s) = row.and_then(|r| r["since"].as_f64()).filter(|s| *s > 0.0) {
            m["since"] = json!(s);
        }
        m
    }

    fn infos(links: &[&Value], rows: &HashMap<String, Value>) -> Vec<Value> {
        let mut panes: Vec<Value> = links.iter().map(|l| Tg::pane_info(l, rows)).collect();
        unique_names(&mut panes);
        panes
    }

    pub fn answer_here(&self, req: &Value) -> Option<Value> {
        let action = req["action"].as_str()?;
        if !matches!(action, "status" | "send" | "answer") {
            return None;
        }
        let links: Vec<Value> = {
            let st = self.lock();
            if !st.panes_seen {
                return None;
            }
            st.links.iter().filter(|l| agent_link(l)).cloned().collect()
        };
        if action == "answer" {
            return self.local_answer(req, &links);
        }
        let project = req["project"].as_str().unwrap_or("");
        let nested: Vec<String> = req["nested"].as_array().map(|a| a.iter().filter_map(|n| n.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let mine: Vec<&Value> = links.iter().filter(|l| owns(l["cwd"].as_str().unwrap_or(""), project, &nested)).collect();
        if mine.is_empty() || !self.all_linked(&mine, project, &nested) {
            return None;
        }
        let rows = self.terminals(&mine)?;
        if action == "status" {
            return Some(json!({ "ok": true, "action": "status", "panes": Tg::infos(&mine, &rows) }));
        }
        self.local_send(req, &mine, &rows)
    }

    fn local_send(&self, req: &Value, mine: &[&Value], rows: &HashMap<String, Value>) -> Option<Value> {
        if req.get("images").is_some_and(|i| !i.is_null()) {
            return None;
        }
        let target = &req["target"];
        let link: &Value = match target["kind"].as_str() {
            Some("terminal") => mine.iter().copied().find(|l| l["terminal"] == target["terminalId"])?,
            Some("pane") => mine.iter().copied().find(|l| l["pane"] == target["sessionId"])?,
            Some(_) => return None,
            None if mine.len() == 1 => mine[0],
            None => return Some(json!({ "ok": false, "error": "many", "panes": Tg::infos(mine, rows) })),
        };
        let text = clean_send(req["text"].as_str().unwrap_or(""));
        if text.trim().is_empty() {
            return None;
        }
        let info = Tg::pane_info(link, rows);
        self.type_into(link, &info, &text, req["from"].as_str().unwrap_or("Telegram"))?;
        Some(json!({ "ok": true, "action": "send", "name": info["name"], "queued": false, "terminalId": info["terminalId"] }))
    }

    fn local_answer(&self, req: &Value, links: &[Value]) -> Option<Value> {
        let sid = req["target"]["sessionId"].as_str().filter(|_| req["target"]["kind"] == "pane")?;
        let link = links.iter().find(|l| l["pane"].as_str() == Some(sid))?;
        let text = clean_prompt(req["text"].as_str().unwrap_or(""));
        if text.is_empty() {
            return None;
        }
        let rows = self.terminals(&[link])?;
        let info = Tg::pane_info(link, &rows);
        self.type_into(link, &info, &text, req["from"].as_str().unwrap_or("Telegram"))?;
        Some(json!({ "ok": true, "action": "answer", "name": info["name"], "submitted": true }))
    }

    fn type_into(&self, link: &Value, info: &Value, text: &str, from: &str) -> Option<()> {
        if link["busy"] == true || !TYPE_STATES.contains(&info["status"].as_str().unwrap_or("")) {
            return None;
        }
        let pane = link["pane"].as_str()?;
        let data = paste_data(text);
        if data.len() > TYPE_MAX {
            return None;
        }
        let typed = (self.deps.host)("telegram.type", json!({ "pane": pane, "data": data, "submit": true })).ok()?;
        if typed != true {
            return None;
        }
        (self.deps.emit)(EVENT, json!({ "typed": { "terminalId": info["terminalId"], "pane": pane, "name": info["name"], "from": from, "text": text } }));
        Some(())
    }

    pub fn ask_page(&self, req: Value) -> Value {
        let first = match (self.deps.host)("telegram.ask", json!({ "req": req })) {
            Ok(v) => v,
            Err(_) => return json!({ "ok": false, "error": "unavailable" }),
        };
        let slow = first["ok"] != true && first["error"] == "slow";
        let Some(ask) = first["ask"].as_str().filter(|_| slow) else { return super::sanitize::parse_inbound_result(&first) };
        let Some((chat, thread, first_notice)) = notice_target() else { return json!({ "ok": false, "error": "noReply" }) };
        if first_notice {
            let key = if first["pane"] == true { "wakingPane" } else { "waking" };
            self.post(&chat, thread, inbound(self.vi(), key), Map::new());
        }
        match (self.deps.host)("telegram.askWait", json!({ "ask": ask })) {
            Ok(v) => super::sanitize::parse_inbound_result(&v),
            Err(_) => json!({ "ok": false, "error": "unavailable" }),
        }
    }
}
