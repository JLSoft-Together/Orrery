use super::base::{Entry, Tg};
use super::html::{cell, markup};
use super::inbound::Say;
use super::text::esc;
use serde_json::{json, Value};
use std::sync::Arc;

pub const KINDS: [&str; 3] = ["oa", "oy", "on"];
const WAIT_ROUNDS_MAX: usize = 240;

pub fn label(vi: bool, kind: &str) -> Option<&'static str> {
    Some(match (kind, vi) {
        ("oa", false) => "📥 Open in Orrery",
        ("oa", true) => "📥 Mở trong Orrery",
        ("oy", false) => "✅ Yes",
        ("oy", true) => "✅ Có",
        ("on", false) => "✖ No",
        ("on", true) => "✖ Không",
        _ => return None,
    })
}

pub fn ask_html(vi: bool, plan: &str, title: &str) -> String {
    let t = esc(title);
    match (plan, vi) {
        ("idle", true) => format!("Đóng agent ở terminal ngoài và mở <b>{t}</b> trong Orrery? Lịch sử giữ nguyên."),
        ("idle", false) => format!("Close the agent in the outside terminal and open <b>{t}</b> in Orrery? History stays."),
        ("asking", true) => format!("<b>{t}</b> đang hỏi chủ nhân. Trả lời ở terminal ngoài trước, Orrery chờ rồi mới chuyển. Chờ rồi mở?"),
        ("asking", false) => format!("<b>{t}</b> is asking you a question. Answer it in the outside terminal first; Orrery waits, then moves it. Wait and open?"),
        ("gone", true) => format!("<b>{t}</b> đã thoát ở terminal ngoài. Mở lại trong Orrery?"),
        ("gone", false) => format!("<b>{t}</b> already exited in the outside terminal. Open it in Orrery?"),
        (_, true) => format!("<b>{t}</b> đang chạy việc. Orrery chờ tới khi rảnh rồi mới chuyển, không ngắt giữa chừng. Chờ rồi mở?"),
        (_, false) => format!("<b>{t}</b> is running a turn. Orrery waits until it is idle, never cuts it off. Wait and open?"),
    }
}

pub fn fresh_note(vi: bool) -> &'static str {
    if vi {
        "Session này chưa có tin nhắn nào nên không mở lại được; Orrery mở agent mới trong cùng thư mục."
    } else {
        "This session has no messages yet, so it cannot be resumed; Orrery starts a new agent in the same folder."
    }
}

pub fn ask_text(vi: bool, plan: &str, title: &str, fresh: bool) -> String {
    if !fresh {
        return ask_html(vi, plan, title);
    }
    let t = esc(title);
    let ask = match (plan, vi) {
        ("idle", true) => format!("Đóng agent <b>{t}</b> ở terminal ngoài và mở agent mới trong Orrery?"),
        ("idle", false) => format!("Close the agent <b>{t}</b> in the outside terminal and start a new one in Orrery?"),
        ("gone", true) => format!("<b>{t}</b> đã thoát ở terminal ngoài. Mở agent mới trong Orrery?"),
        ("gone", false) => format!("<b>{t}</b> already exited in the outside terminal. Start a new agent in Orrery?"),
        _ => ask_html(vi, plan, title),
    };
    format!("{ask}\n{}", fresh_note(vi))
}

pub fn reason_text(vi: bool, code: &str) -> &'static str {
    match (code, vi) {
        ("notFound", true) => "không thấy session này nữa",
        ("notFound", false) => "this session is gone",
        ("inPane", true) => "session đã nằm trong pane Orrery",
        ("inPane", false) => "the session is already in an Orrery pane",
        ("provider", true) | ("noSession", true) => "session này không mở lại được",
        ("provider", false) | ("noSession", false) => "this session cannot be resumed",
        ("noCwd", true) => "không biết thư mục của session",
        ("noCwd", false) => "the session folder is unknown",
        ("noPid", true) | ("pid", true) => "không xác minh được tiến trình agent",
        ("noPid", false) | ("pid", false) => "the agent process could not be verified",
        ("self", true) => "agent này chạy Orrery, không đóng được",
        ("self", false) => "this agent runs Orrery itself",
        ("unavailable", true) => "app Orrery trên máy chưa mở",
        ("unavailable", false) => "the Orrery app is not open on the computer",
        ("newTurn", true) => "session vừa bắt đầu turn mới",
        ("newTurn", false) => "the session started a new turn",
        ("session", true) => "session đã đổi",
        ("session", false) => "the session changed",
        ("timeout", true) => "chờ quá lâu, đã dừng chờ",
        ("timeout", false) => "waited too long, gave up",
        ("stuck", true) => "agent không thoát trong 10 giây",
        ("stuck", false) => "the agent did not exit within 10 seconds",
        ("denied", true) => "Windows không cho đóng tiến trình",
        ("denied", false) => "the system refused to stop the process",
        (_, true) => "không làm được",
        (_, false) => "could not do it",
    }
}

pub fn result_html(vi: bool, title: &str, res: &Value) -> String {
    let t = esc(title);
    if res["ok"] != true {
        let why = reason_text(vi, res["error"].as_str().unwrap_or(""));
        return if vi { format!("Không mở được <b>{t}</b> trong Orrery: {why}.") } else { format!("Could not open <b>{t}</b> in Orrery: {why}.") };
    }
    match (res["stage"].as_str().unwrap_or(""), vi) {
        ("open", true) => format!("Đã mở <b>{t}</b> trong Orrery."),
        ("open", false) => format!("Opened <b>{t}</b> in Orrery."),
        ("canceled", true) => format!("Đã huỷ chuyển <b>{t}</b>."),
        ("canceled", false) => format!("Stopped moving <b>{t}</b>."),
        ("waiting", true) => format!("Đang chờ <b>{t}</b> rảnh để chuyển vào Orrery."),
        ("waiting", false) => format!("Waiting for <b>{t}</b> to be idle before moving it."),
        ("asking", true) => format!("<b>{t}</b> đang hỏi chủ nhân. Trả lời ở terminal ngoài trước."),
        ("asking", false) => format!("<b>{t}</b> is asking you. Answer it in the outside terminal first."),
        _ => {
            let why = reason_text(vi, res["reason"].as_str().unwrap_or(""));
            if vi { format!("Không mở được <b>{t}</b> trong Orrery: {why}.") } else { format!("Could not open <b>{t}</b> in Orrery: {why}.") }
        }
    }
}

pub fn is_final(res: &Value) -> bool {
    res["ok"] != true || matches!(res["stage"].as_str(), Some("open" | "failed" | "canceled") | None)
}

impl Tg {
    pub fn is_external(&self, terminal: &str) -> bool {
        self.host("telegram.adopt", json!({"op": "external", "terminalId": terminal})).is_some_and(|v| v["external"] == true)
    }

    pub fn with_adopt(&self, keys: Option<Value>, e: &Value, base: &Entry, vi: bool) -> Option<Value> {
        let Some(terminal) = e["terminalId"].as_str().filter(|t| !t.is_empty() && self.is_external(t)) else { return keys };
        let key = self.add_action(Entry { kind: "oa".into(), terminal_id: terminal.into(), ..base.clone() });
        let row = markup(vi, &[vec![cell("oa", &key)]])["inline_keyboard"][0].clone();
        let mut keys = keys.unwrap_or_else(|| json!({"inline_keyboard": []}));
        if let Some(rows) = keys["inline_keyboard"].as_array_mut() {
            rows.push(row);
        }
        Some(keys)
    }

    pub fn on_adopt(self: &Arc<Self>, id: &str, kind: &str, key: &str, entry: &Entry, cb: &Value) {
        let vi = self.vi();
        let msg_id = cb["message"]["message_id"].as_i64();
        let to = Say::Post(entry.chat_id.clone(), entry.thread_id);
        match kind {
            "oa" => {
                let res = self.host("telegram.adopt", json!({"op": "start", "terminalId": entry.terminal_id})).unwrap_or_else(|| json!({"ok": false, "error": "unavailable"}));
                if res["ok"] != true {
                    self.answer(id, Some(reason_text(vi, res["error"].as_str().unwrap_or(""))));
                    return;
                }
                self.answer(id, None);
                let title = res["title"].as_str().unwrap_or(&entry.name).to_owned();
                let base = Entry { terminal_id: entry.terminal_id.clone(), chat_id: entry.chat_id.clone(), thread_id: entry.thread_id, name: title.clone(), by: cb["from"]["id"].as_f64().map(|f| f as i64), extra: res["stamp"].as_str().map(str::to_owned), ..Entry::default() };
                let yes = self.add_action(Entry { kind: "oy".into(), ..base.clone() });
                let no = self.add_action(Entry { kind: "on".into(), ..base });
                let html = ask_text(vi, res["plan"].as_str().unwrap_or(""), &title, res["fresh"] == true);
                self.say(&to, &html, Some(markup(vi, &[vec![cell("oy", &yes), cell("on", &no)]])));
            }
            "on" => {
                super::jsx::js_remove(&mut self.lock().actions, key);
                self.answer(id, None);
                self.clear_markup(&entry.chat_id, msg_id);
            }
            _ => {
                super::jsx::js_remove(&mut self.lock().actions, key);
                self.answer(id, None);
                self.clear_markup(&entry.chat_id, msg_id);
                let mut req = json!({"op": "confirm", "terminalId": entry.terminal_id});
                if let Some(stamp) = entry.extra.as_deref() {
                    req["stamp"] = json!(stamp);
                }
                let res = self.host("telegram.adopt", req).unwrap_or_else(|| json!({"ok": false, "error": "unavailable"}));
                let title = entry.name.clone();
                self.say(&to, &result_html(vi, &title, &res), None);
                if is_final(&res) {
                    return;
                }
                let flow = res["flow"].as_str().unwrap_or("").to_owned();
                let (chat, thread) = (entry.chat_id.clone(), entry.thread_id);
                self.spawn(move |tg| tg.follow_adopt(&flow, &title, &Say::Post(chat, thread), vi));
            }
        }
    }

    pub fn follow_adopt(&self, flow: &str, title: &str, to: &Say, vi: bool) {
        for _ in 0..WAIT_ROUNDS_MAX {
            let Some(res) = self.host("telegram.adopt", json!({"op": "wait", "flow": flow})) else { return };
            if is_final(&res) {
                self.say(to, &result_html(vi, title, &res), None);
                return;
            }
        }
    }
}
