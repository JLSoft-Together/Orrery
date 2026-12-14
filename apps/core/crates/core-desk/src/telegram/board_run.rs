use super::base::{Entry, Tg};
use super::board::{board_html, clamp_page, muted, page_range, pages, row_from, toggle_mute, Board, BoardRow, BOARDS_MAX, BOARD_EDIT_MS, BOARD_TTL_MS};
use super::html::{cell, cell_t, markup, Row};
use super::inbound::{has_terminal, pane_terminal, Say};
use super::message::TgMessage;
use super::sanitize::TAIL_DEFAULT;
use super::shape::Route;
use super::text_act::act1;
use super::text_board::{muted_toast, tb, unmuted_toast};
use super::text_more::pick;
use serde_json::{json, Value};
use std::sync::Arc;

const BOARD_KINDS: [&str; 3] = ["bt", "bs", "bm"];

impl Tg {
    fn board_entry(&self, kind: &str, b: &Board, project: &str, name: &str, extra: Option<String>) -> String {
        self.add_action(Entry { kind: kind.into(), project: project.into(), cwd: project.into(), name: name.into(), chat_id: b.chat.clone(), thread_id: b.thread, extra, ..Entry::default() })
    }

    fn live_key(&self, key: &str) -> bool {
        super::jsx::js_get(&self.lock().actions, key).is_some()
    }

    fn row_keys(&self, b: &mut Board, r: &Route) -> [String; 3] {
        if let Some((_, keys)) = b.row_keys.iter().find(|(p, _)| *p == r.project) {
            if keys.iter().all(|k| self.live_key(k)) {
                return keys.clone();
            }
        }
        let keys = BOARD_KINDS.map(|k| self.board_entry(k, b, &r.project, &r.label, None));
        b.row_keys.retain(|(p, _)| *p != r.project);
        b.row_keys.push((r.project.clone(), keys.clone()));
        keys
    }

    fn page_keys(&self, b: &mut Board) -> Vec<String> {
        if b.page_keys.len() == 2 && b.page_keys.iter().all(|k| self.live_key(k)) {
            return b.page_keys.clone();
        }
        b.page_keys = ["-1", "1"].iter().map(|d| self.board_entry("bp", b, "", "", Some(d.to_string()))).collect();
        b.page_keys.clone()
    }

    fn render_board(&self, b: &mut Board) -> (String, String, Value) {
        let vi = self.vi();
        let now = self.now();
        let routes = self.chat_routes(&b.chat);
        let mutes = self.lock().muted.clone();
        b.page = clamp_page(b.page as i64, routes.len());
        let range = page_range(b.page, routes.len());
        let rows: Vec<BoardRow> = routes
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let panes = if range.contains(&i) { self.status_panes(&r.project) } else { None };
                row_from(&r.label, panes.as_deref(), muted(&mutes, &r.project, now).map(|u| self.local(u).hhmm()))
            })
            .collect();
        let mut kb: Vec<Row> = Vec::new();
        for r in &routes[range] {
            let keys = self.row_keys(b, r);
            let mute = if muted(&mutes, &r.project, now).is_some() { "🔔" } else { "🔕 2h" };
            kb.push(vec![cell_t("bt", &keys[0], &r.label), cell("bs", &keys[1]), cell_t("bm", &keys[2], mute)]);
        }
        if pages(routes.len()) > 1 {
            let pk = self.page_keys(b);
            kb.push(vec![cell_t("bp", &pk[0], "‹"), cell_t("bp", &pk[1], "›")]);
        }
        let body = board_html(vi, "", b.page, &rows);
        (board_html(vi, &self.local(now).hhmm(), b.page, &rows), body, markup(vi, &kb))
    }

    pub fn open_board(self: &Arc<Self>, msg: &TgMessage) {
        let vi = self.vi();
        if self.chat_routes(&msg.chat_id).is_empty() {
            self.reply(msg, tb(vi, "noProjects"), None);
            return;
        }
        let old: Vec<Board> = {
            let mut st = self.lock();
            let (gone, keep): (Vec<Board>, Vec<Board>) = std::mem::take(&mut st.boards).into_iter().partition(|b| b.chat == msg.chat_id);
            st.boards = keep;
            gone
        };
        for b in old {
            self.drop_board(&b);
        }
        let now = self.now();
        let mut b = Board { chat: msg.chat_id.clone(), thread: msg.thread_id, opened: now, at: now, ..Board::default() };
        let (html, body, keys) = self.render_board(&mut b);
        let Some(id) = self.reply(msg, &html, Some(keys.clone())) else { return };
        b.message_id = id;
        b.html = body;
        b.keys = keys;
        let evicted: Vec<Board> = {
            let mut st = self.lock();
            st.boards.push(b);
            let extra = st.boards.len().saturating_sub(BOARDS_MAX);
            st.boards.drain(..extra).collect()
        };
        for b in evicted {
            self.drop_board(&b);
        }
    }

    fn drop_board(&self, b: &Board) {
        {
            let mut st = self.lock();
            let keys: Vec<&String> = b.row_keys.iter().flat_map(|(_, k)| k.iter()).chain(b.page_keys.iter()).collect();
            st.actions.retain(|(k, _)| !keys.contains(&k));
        }
        self.clear_markup(&b.chat, Some(b.message_id));
    }

    pub fn board_tick(self: &Arc<Self>) {
        let now = self.now();
        let (chats, old): (Vec<String>, Vec<Board>) = {
            let mut st = self.lock();
            let (old, keep): (Vec<Board>, Vec<Board>) = std::mem::take(&mut st.boards).into_iter().partition(|b| now - b.opened > BOARD_TTL_MS);
            st.boards = keep;
            (st.boards.iter().filter(|b| now - b.at >= BOARD_EDIT_MS).map(|b| b.chat.clone()).collect(), old)
        };
        for b in old {
            self.drop_board(&b);
        }
        for chat in chats {
            self.refresh_board(&chat);
        }
    }

    fn refresh_board(self: &Arc<Self>, chat: &str) {
        let Some(mut b) = self.lock().boards.iter().find(|b| b.chat == chat).cloned() else { return };
        let (html, body, keys) = self.render_board(&mut b);
        let now = self.now();
        let mut gone = false;
        if body != b.html || keys != b.keys {
            if self.hold_left(chat) > 0 || !self.take(chat) {
                return;
            }
            let edit = self.call_json("editMessageText", json!({"chat_id": b.chat, "message_id": b.message_id, "text": html, "parse_mode": "HTML", "disable_web_page_preview": true, "reply_markup": keys}));
            if edit.ok() || edit.error() == Some("status") {
                b.html = body;
                b.keys = keys;
            }
            gone = edit.error() == Some("chat");
        }
        b.at = now;
        let mut st = self.lock();
        let pos = st.boards.iter().position(|x| x.chat == b.chat && x.message_id == b.message_id);
        match (pos, gone) {
            (Some(p), true) => {
                st.boards.remove(p);
            }
            (Some(p), false) => st.boards[p] = b,
            _ => {}
        }
    }

    pub fn is_muted(&self, project: &str) -> bool {
        let now = self.now();
        muted(&self.lock().muted, project, now).is_some()
    }

    pub fn on_board_key(self: &Arc<Self>, id: &str, kind: &str, entry: &Entry, cb: &Value) {
        let vi = self.vi();
        let to = Say::Post(entry.chat_id.clone(), entry.thread_id);
        match kind {
            "bm" => {
                let now = self.now();
                let until = toggle_mute(&mut self.lock().muted, &entry.project, now);
                let toast = match until {
                    Some(u) => muted_toast(vi, &entry.name, &self.local(u).hhmm()),
                    None => unmuted_toast(vi, &entry.name),
                };
                self.answer(id, Some(&toast));
                self.refresh_board(&entry.chat_id);
            }
            "bp" => {
                self.answer(id, None);
                let step = entry.extra.as_deref().and_then(|e| e.parse::<i64>().ok()).unwrap_or(0);
                let msg_id = cb["message"]["message_id"].as_i64();
                {
                    let mut st = self.lock();
                    if let Some(b) = st.boards.iter_mut().find(|b| b.chat == entry.chat_id && Some(b.message_id) == msg_id) {
                        b.page = (b.page as i64 + step).max(0) as usize;
                    }
                }
                self.refresh_board(&entry.chat_id);
            }
            _ => {
                self.answer(id, None);
                let open: Vec<Value> = self.panes(&entry.project, None).into_iter().filter(has_terminal).collect();
                let what = if kind == "bt" { "tail" } else { "stop" };
                match open.len() {
                    0 => {
                        self.say(&to, tb(vi, "noPane"), None);
                    }
                    1 if kind == "bt" => {
                        let html = self.tail_text(&pane_terminal(&open[0]).unwrap_or_default(), &entry.project, TAIL_DEFAULT);
                        self.say(&to, &html, None);
                    }
                    1 => {
                        let p = &open[0];
                        let name = p["name"].as_str().unwrap_or("").to_string();
                        let key = self.add_action(Entry { kind: "st".into(), terminal_id: pane_terminal(p).unwrap_or_default(), name: name.clone(), since: p["since"].as_f64().filter(|s| *s != 0.0), ..entry.clone() });
                        self.say(&to, &act1(vi, "stopAsk", &name), Some(markup(vi, &[vec![cell("st", &key)]])));
                    }
                    n => {
                        let pk = if kind == "bt" { "tl" } else { "st" };
                        let rows: Vec<Row> = open
                            .iter()
                            .take(8)
                            .map(|p| {
                                let e = Entry { kind: pk.into(), terminal_id: pane_terminal(p).unwrap_or_default(), name: p["name"].as_str().unwrap_or("").into(), since: p["since"].as_f64().filter(|s| *s != 0.0), extra: (pk == "tl").then(|| TAIL_DEFAULT.to_string()), ..entry.clone() };
                                vec![cell_t(pk, &self.add_action(e), &self.pane_label(p, vi))]
                            })
                            .collect();
                        self.say(&to, &pick(vi, n, what), Some(markup(vi, &rows)));
                    }
                }
            }
        }
    }
}
