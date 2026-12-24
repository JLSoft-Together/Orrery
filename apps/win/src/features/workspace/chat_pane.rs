use super::layout::{TabId, ViewMode};
use super::view::WorkspaceView;
use super::chat::{ChatLook, chat_view};
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{TextArea, TextAreaEvent, Timer};
use crate::ui::tokens::parts::Chat;
use crate::vm::channels::request;
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::model::VmModel;
use crate::vm::pane_input::{AnswerOutcome, PaneInput};
use core_vm::chat::model::{ChatBody, ChatItem, ChatLog, ChatPoll, apply_items, apply_page, chat_view as ordered, parse_chat_page, parse_chat_poll};
use core_vm::markdown::MdBlock;
use gpui::{App, Context, Entity, FocusHandle, Focusable, IntoElement, Render, ScrollHandle, Subscription, Window, prelude::*};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

pub const POLL_EVERY: Duration = Duration::from_millis(1500);

pub fn note_key(out: AnswerOutcome) -> Option<&'static str> {
    match out {
        AnswerOutcome::Sent => None,
        AnswerOutcome::Busy => Some("chat.sendMenu"),
        AnswerOutcome::Draft => Some("chat.sendDraft"),
        AnswerOutcome::Changed => Some("chat.sendUnsure"),
        AnswerOutcome::TextOnly => Some("chat.sendTextOnly"),
        AnswerOutcome::Refused | AnswerOutcome::Unavailable => Some("chat.sendFailed"),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub item: ChatItem,
    pub blocks: Option<Rc<Vec<MdBlock>>>,
}

pub fn rows(log: &ChatLog, old: &[Row]) -> Vec<Row> {
    let known: HashMap<&str, &Row> = old.iter().map(|r| (r.item.id.as_str(), r)).collect();
    ordered(log)
        .into_iter()
        .map(|item| match known.get(item.id.as_str()) {
            Some(r) if r.item == item => (*r).clone(),
            _ => {
                let blocks = match &item.body {
                    ChatBody::Ai { text, .. } => Some(Rc::new(core_vm::markdown::layout(text))),
                    _ => None,
                };
                Row { item, blocks }
            }
        })
        .collect()
}

pub struct ChatPane {
    vm: Entity<VmModel>,
    session: String,
    input: Arc<dyn PaneInput>,
    field: Entity<TextArea>,
    log: ChatLog,
    rows: Vec<Row>,
    scroll: ScrollHandle,
    visible: bool,
    asking: bool,
    sending: bool,
    note: Option<&'static str>,
    _subs: Vec<Subscription>,
    poll: Timer,
}

impl Focusable for ChatPane {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.field.focus_handle(cx)
    }
}

impl ChatPane {
    pub fn new(session: &str, vm: Entity<VmModel>, input: Arc<dyn PaneInput>, cx: &mut Context<Self>) -> ChatPane {
        let field = cx.new(|cx| TextArea::new("chat", Default::default(), cx).chat());
        let subs = vec![
            cx.observe(&vm, |_, _, cx| cx.notify()),
            cx.subscribe(&field, |this, _, ev: &TextAreaEvent, cx| match ev {
                TextAreaEvent::Submit => this.send(cx),
                TextAreaEvent::Changed(_) => {
                    this.note = None;
                    cx.notify();
                }
            }),
        ];
        let mut pane = ChatPane {
            vm,
            session: session.to_owned(),
            input,
            field,
            log: ChatLog::default(),
            rows: Vec::new(),
            scroll: ScrollHandle::new(),
            visible: true,
            asking: false,
            sending: false,
            note: None,
            _subs: subs,
            poll: Timer::default(),
        };
        pane.tick(cx);
        pane
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        self.refresh(cx);
        self.poll.set(cx, POLL_EVERY, |this, cx| this.tick(cx));
    }

    pub fn set_visible(&mut self, on: bool) {
        self.visible = on;
    }

    pub fn field(&self) -> &Entity<TextArea> {
        &self.field
    }

    fn key(&self) -> String {
        format!("chat-pane:{}", self.session)
    }

    fn ask(&self, cx: &App) -> Option<Value> {
        let vm = self.vm.read(cx);
        let term = vm.state.terminal(&self.session)?;
        let codex = term.provider.as_deref() == Some("codex");
        let id = if codex { term.codex_session_id.as_ref() } else { term.claude_session_id.as_ref() }?;
        let op = if self.log.r#gen.is_some() { "poll" } else { "page" };
        Some(json!({ "op": op, "key": self.key(), "agent": if codex { "codex" } else { "claude" }, "session": id, "cwd": term.cwd.clone().unwrap_or_default(), "gen": self.log.r#gen }))
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        if !self.visible || self.asking {
            return;
        }
        let Some(ask) = self.ask(cx) else { return };
        let paged = ask["op"] == "page";
        self.asking = true;
        request(cx, "ccm:chat", vec![ask], move |this, reply, cx| {
            this.asking = false;
            if let Ok(v) = reply {
                this.take(&v, paged, cx);
            }
        });
    }

    fn take(&mut self, v: &Value, paged: bool, cx: &mut Context<Self>) {
        let next = if paged {
            parse_chat_page(v).map(|p| apply_page(&self.log, &p, false))
        } else {
            match parse_chat_poll(v) {
                Some(ChatPoll::Items { r#gen, items, .. }) => {
                    let a = apply_items(&self.log, &r#gen, &items);
                    Some(if a.stale { ChatLog { r#gen: None, ..a.log } } else { a.log })
                }
                Some(ChatPoll::Reset { .. }) => Some(ChatLog { r#gen: None, ..self.log.clone() }),
                None => None,
            }
        };
        let Some(next) = next.filter(|n| *n != self.log) else { return };
        let again = next.r#gen.is_none();
        let stick = self.rows.is_empty() || self.at_bottom();
        self.log = next;
        self.rows = rows(&self.log, &self.rows);
        if stick {
            self.scroll.scroll_to_bottom();
        }
        cx.notify();
        if again {
            self.refresh(cx);
        }
    }

    fn at_bottom(&self) -> bool {
        self.scroll.max_offset().y + self.scroll.offset().y <= Chat::NEAR_BOTTOM
    }

    pub fn send(&mut self, cx: &mut Context<Self>) {
        let text = self.field.read(cx).text().to_owned();
        if self.sending || text.trim().is_empty() {
            return;
        }
        let machine = self.vm.read(cx).state_of(&self.session).map_or_else(|| LOCAL_ID.to_owned(), |(m, _)| m.id.clone());
        let target = SessionRef { machine, id: self.session.clone() };
        let input = self.input.clone();
        self.sending = true;
        self.note = None;
        cx.spawn(async move |this, cx| {
            let sent = text.clone();
            let out = cx.background_spawn(async move { input.prompt(&target, &sent) }).await;
            let _ = this.update(cx, |p, cx| {
                p.sending = false;
                p.note = note_key(out);
                if matches!(out, AnswerOutcome::Sent | AnswerOutcome::TextOnly) && p.field.read(cx).text() == text {
                    p.field.update(cx, |f, cx| f.set_text("", cx));
                    p.note = note_key(out);
                }
                p.scroll.scroll_to_bottom();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl Render for ChatPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ready = !self.sending && !self.field.read(cx).text().trim().is_empty();
        let send = cx.listener(|this, _: &gpui::ClickEvent, _, cx| this.send(cx));
        let vm = self.vm.read(cx);
        let state = vm.state_of(&self.session).map(|(_, s)| s);
        let codex = state.and_then(|s| s.terminal(&self.session)).is_some_and(|t| t.provider.as_deref() == Some("codex"));
        let agent = t(cx, if codex { "sbar.codex" } else { "sbar.claude" });
        let hint = t_args(cx, "chat.composer", &[("agent", agent.to_string())]);
        self.field.update(cx, |f, _| f.set_placeholder(hint));
        let state = self.vm.read(cx).state_of(&self.session).map(|(_, s)| s);
        let look = ChatLook { rows: &self.rows, field: self.field.clone(), scroll: &self.scroll, note: self.note, ready };
        chat_view(state, &self.session, window.viewport_size().width, look, send, cx)
    }
}

impl WorkspaceView {
    pub fn chat_for(&mut self, id: TabId, session: &str, cx: &mut Context<Self>) -> Entity<ChatPane> {
        if let Some(c) = self.chats.get(&id) {
            return c.clone();
        }
        let (vm, input, sid) = (self.vm.clone(), self.input.clone(), session.to_owned());
        let pane = cx.new(|cx| ChatPane::new(&sid, vm, input, cx));
        self.chats.insert(id, pane.clone());
        pane
    }

    pub(super) fn sync_chats(&mut self, cx: &mut Context<Self>) {
        let shown: Vec<TabId> = self.layout.groups.iter().filter_map(|g| g.active_tab()).filter(|t| t.mode == ViewMode::Chat).map(|t| t.id).collect();
        let live: Vec<TabId> = self.layout.tab_ids().collect();
        self.chats.retain(|id, _| live.contains(id));
        for (id, pane) in &self.chats {
            pane.update(cx, |p, _| p.set_visible(shown.contains(id)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log(v: Value) -> ChatLog {
        apply_page(&ChatLog::default(), &parse_chat_page(&v).expect("page"), false)
    }

    #[test]
    fn unchanged_answers_keep_their_parsed_blocks() {
        let page = |tail: &str| json!({ "ok": true, "gen": "g", "items": [{ "k": "me", "id": "a", "seq": 1, "text": "hi" }, { "k": "ai", "id": "b", "seq": 2, "text": "**yes**" }, { "k": "ai", "id": "c", "seq": 3, "text": tail }] });
        let first = rows(&log(page("one")), &[]);
        assert_eq!(first.len(), 3);
        assert!(first[0].blocks.is_none());
        let next = rows(&log(page("two")), &first);
        let same = |i: usize| matches!((&first[i].blocks, &next[i].blocks), (Some(a), Some(b)) if Rc::ptr_eq(a, b));
        assert!(same(1) && !same(2));
    }

    #[test]
    fn every_failed_send_tells_the_owner_why() {
        assert_eq!(note_key(AnswerOutcome::Sent), None);
        for out in [AnswerOutcome::Busy, AnswerOutcome::Draft, AnswerOutcome::Changed, AnswerOutcome::TextOnly, AnswerOutcome::Refused, AnswerOutcome::Unavailable] {
            assert!(note_key(out).is_some(), "{out:?}");
        }
    }
}
