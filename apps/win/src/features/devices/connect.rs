use super::view::DevicesView;
use crate::ui::i18n::{t, t_args};
use crate::vm::channels::{self, Load};
use crate::vm::devices::{self as dv};
use crate::vm::devices_conn::{ALIAS_MAX, RowAction, conn_error_key, first_failure, remembered};
use gpui::{AppContext, Context, SharedString, Task, Window};
use serde_json::{Value, json};

#[derive(Default)]
pub struct ConnectState {
    pub(super) shown: bool,
    pub(super) hold_tail: Option<Task<()>>,
    pub(super) renaming: Option<String>,
    pub(super) row_busy: std::collections::HashSet<String>,
    pub(super) discovering: bool,
}

pub(super) fn conn_message(r: &dv::DevResult, cx: &gpui::App) -> String {
    match r.error.as_deref().filter(|e| !e.is_empty()) {
        Some(code) => conn_error_key(code).map_or_else(|| code.to_owned(), |k| t(cx, k).to_string()),
        None => r.detail.clone().unwrap_or_else(|| t(cx, "devices.failed").to_string()),
    }
}

impl DevicesView {
    pub fn renaming(&self) -> Option<&str> {
        self.conn.renaming.as_deref()
    }

    pub fn row_busy(&self, id: &str) -> bool {
        self.conn.row_busy.contains(id)
    }

    pub fn discovering(&self) -> bool {
        self.conn.discovering
    }

    pub fn auto_connect(&self) -> bool {
        self.snap.ready().is_some_and(|s| s.auto_connect)
    }

    pub fn remembered_ids(&self) -> Vec<String> {
        self.snap.ready().map(|s| remembered(&s.devices)).unwrap_or_default()
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    fn hold(&mut self, on: bool, cx: &mut Context<Self>) {
        let hub = channels::hub(cx);
        let prev = self.conn.hold_tail.take();
        self.conn.hold_tail = Some(cx.background_spawn(async move {
            if let Some(p) = prev {
                p.await;
            }
            let _ = hub.call("ccm:dev-hold", &[json!(on)]);
        }));
    }

    pub fn set_shown(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.conn.shown == on {
            return;
        }
        self.conn.shown = on;
        self.hold(on, cx);
        if on && matches!(self.snap, Load::Ready(_)) {
            self.reload(cx);
        }
    }

    pub(super) fn release(&mut self, cx: &mut gpui::App) {
        if !self.conn.shown {
            return;
        }
        let hub = channels::hub(cx);
        let prev = self.conn.hold_tail.take();
        cx.background_executor()
            .spawn(async move {
                if let Some(p) = prev {
                    p.await;
                }
                let _ = hub.call("ccm:dev-hold", &[json!(false)]);
            })
            .detach();
    }

    fn call_rows(&mut self, channel: &'static str, args: Vec<Value>, ids: Vec<String>, cx: &mut Context<Self>) {
        self.conn.row_busy.extend(ids.iter().cloned());
        self.note = None;
        channels::request(cx, channel, args, move |this, r, cx| {
            for id in &ids {
                this.conn.row_busy.remove(id);
            }
            this.note = match r {
                Ok(v) => first_failure(&v).map(|f| conn_message(&f, cx)),
                Err(e) => Some(t_args(cx, e.key(), &[("detail", e.detail())]).to_string()),
            };
            this.reload(cx);
        });
        cx.notify();
    }

    pub fn row_action(&mut self, action: RowAction, id: &str, cx: &mut Context<Self>) {
        if self.row_busy(id) {
            return;
        }
        let arg = match action {
            RowAction::ToWifi => json!(id),
            _ => json!([id]),
        };
        self.call_rows(action.channel(), vec![arg], vec![id.to_owned()], cx);
    }

    pub fn connect_remembered(&mut self, cx: &mut Context<Self>) {
        let ids = self.remembered_ids();
        if ids.is_empty() || ids.iter().any(|i| self.row_busy(i)) {
            return;
        }
        self.call_rows("ccm:dev-connect-many", vec![json!(ids)], ids, cx);
    }

    pub fn discover(&mut self, cx: &mut Context<Self>) {
        if self.conn.discovering {
            return;
        }
        self.conn.discovering = true;
        self.note = None;
        channels::request(cx, "ccm:dev-discover", Vec::new(), |this, r, cx| {
            this.conn.discovering = false;
            this.note = match r {
                Ok(v) => first_failure(&v).map(|f| conn_message(&f, cx)),
                Err(e) => Some(t_args(cx, e.key(), &[("detail", e.detail())]).to_string()),
            };
            this.reload(cx);
        });
        cx.notify();
    }

    pub fn set_auto_connect(&mut self, on: bool, cx: &mut Context<Self>) {
        channels::request(cx, "ccm:dev-auto-connect", vec![json!(on)], move |this, r, cx| {
            match r {
                Ok(v) => match first_failure(&v) {
                    None => {
                        if let Load::Ready(s) = &mut this.snap {
                            s.auto_connect = on;
                        }
                    }
                    Some(f) => this.note = Some(conn_message(&f, cx)),
                },
                Err(e) => this.note = Some(t_args(cx, e.key(), &[("detail", e.detail())]).to_string()),
            }
            cx.notify();
        });
    }

    fn alias_of(&self, id: &str) -> Option<String> {
        self.snap.ready()?.devices.iter().find(|d| d.id == id).map(|d| d.alias.clone().unwrap_or_default())
    }

    pub fn begin_rename(&mut self, id: &str, window: Option<&mut Window>, cx: &mut Context<Self>) {
        let Some(alias) = self.alias_of(id) else { return };
        self.conn.renaming = Some(id.to_owned());
        self.rename.update(cx, |i, cx| i.set_text(&alias, cx));
        if let Some(w) = window {
            let h = gpui::Focusable::focus_handle(self.rename.read(cx), cx);
            w.focus(&h, cx);
        }
        cx.notify();
    }

    pub fn set_rename_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.rename.update(cx, |i, cx| i.set_text(text, cx));
    }

    pub fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        self.conn.renaming = None;
        cx.notify();
    }

    pub fn commit_rename(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.conn.renaming.take() else { return };
        cx.notify();
        let text = self.rename.read(cx).text().trim().to_owned();
        if self.alias_of(&id).as_deref() == Some(text.as_str()) {
            return;
        }
        if text.encode_utf16().count() > ALIAS_MAX {
            self.note = Some(t_args(cx, "devices.conn.aliasLong", &[("max", ALIAS_MAX.to_string())]).to_string());
            return;
        }
        let args = dv::dev_alias_args(&id, &text).as_array().cloned().unwrap_or_default();
        self.call_rows("ccm:dev-alias", args, vec![id], cx);
    }

    pub(super) fn busy_note(&self, cx: &gpui::App) -> Option<SharedString> {
        self.conn.discovering.then(|| t(cx, "devices.conn.discovering"))
    }
}
