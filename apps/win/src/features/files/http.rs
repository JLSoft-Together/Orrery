use super::http_env::{pick_env, remember, remembered, request_at};
use super::http_model::{HttpOutcome, dynamic, load_envs, parse_outcome, send_args};
use super::load::hub_of;
use super::view::{FilesView, Viewer};
use crate::ui::kit::Timer;
use crate::vm::channels::{Reply, hub, request};
use crate::vm::prefs_store;
use core_vm::http_file::{HttpEnvs, HttpFile, build_request, env_names, env_vars, is_http_file, parse_http_file};
use gpui::{AppContext, ClipboardItem, Context};
use serde_json::json;
use std::rc::Rc;
use std::time::Duration;

pub const LIST_DEBOUNCE_MS: u64 = 300;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HttpTab {
    #[default]
    Body,
    Headers,
}

#[derive(Default)]
pub(super) struct HttpState {
    pub open: bool,
    pub parsed: Option<Rc<HttpFile>>,
    pub public: Option<HttpEnvs>,
    pub private: Option<HttpEnvs>,
    pub env: Option<String>,
    pub sending: Option<(usize, String)>,
    pub result: Option<(usize, HttpOutcome)>,
    pub warn: Option<(usize, Vec<String>)>,
    pub tab: HttpTab,
    pub seq: u64,
    pub token: u64,
    pub env_token: u64,
    pub at: Option<usize>,
    pub envs_for: Option<String>,
    pub debounce: Timer,
}

impl FilesView {
    pub fn http_supported(&self) -> bool {
        self.viewer == Viewer::Text && self.open.as_deref().is_some_and(is_http_file)
    }

    pub fn http_open(&self) -> bool {
        self.http.open
    }

    pub fn http_requests(&self) -> usize {
        self.http.parsed.as_ref().map_or(0, |f| f.requests.len())
    }

    pub fn http_envs(&self) -> Vec<String> {
        env_names(&[self.http.public.as_ref(), self.http.private.as_ref()])
    }

    pub fn http_env(&self) -> Option<&str> {
        self.http.env.as_deref()
    }

    pub fn http_sending(&self) -> Option<usize> {
        self.http.sending.as_ref().map(|s| s.0)
    }

    pub fn http_result(&self) -> Option<&HttpOutcome> {
        self.http.result.as_ref().map(|r| &r.1)
    }

    pub fn http_missing(&self) -> Option<&[String]> {
        self.http.warn.as_ref().map(|w| w.1.as_slice())
    }

    pub fn toggle_http(&mut self, cx: &mut Context<Self>) {
        self.http.open = !self.http.open;
        if self.http.open {
            self.refresh_http(cx);
            self.http.envs_for = self.open.clone();
            self.reload_envs(cx);
        }
        cx.notify();
    }

    pub fn http_at(&self) -> Option<usize> {
        self.http.at
    }

    pub(super) fn track_http_caret(&mut self, cx: &mut Context<Self>) {
        if !self.http.open {
            return;
        }
        let line = self.edit.as_ref().map(|e| e.editor.read(cx).caret().line + 1);
        let at = self.http.parsed.as_ref().zip(line).and_then(|(f, l)| request_at(f, l));
        if at != self.http.at {
            self.http.at = at;
            cx.notify();
        }
    }

    pub fn set_http_env(&mut self, name: Option<String>, cx: &mut Context<Self>) {
        if let Some(path) = self.open.clone() {
            let keep = name.clone();
            prefs_store::update(cx, |p| remember(&mut p.ccm, &path, keep.as_deref()));
        }
        self.http.env = name;
        self.http.warn = None;
        cx.notify();
    }

    pub fn set_http_tab(&mut self, tab: HttpTab, cx: &mut Context<Self>) {
        self.http.tab = tab;
        cx.notify();
    }

    pub(super) fn schedule_http(&mut self, cx: &mut Context<Self>) {
        if !self.http.open {
            return;
        }
        self.http.debounce.set(cx, Duration::from_millis(LIST_DEBOUNCE_MS), |v: &mut FilesView, cx| v.refresh_http(cx));
    }

    pub(super) fn refresh_http(&mut self, cx: &mut Context<Self>) {
        if !self.http.open || !self.http_supported() {
            return;
        }
        self.http.token += 1;
        let mine = self.http.token;
        let text = match self.edit.as_ref() {
            Some(e) => e.editor.read(cx).text(),
            None => self.lines.join("\n"),
        };
        let task = cx.background_spawn(async move { parse_http_file(&text) });
        cx.spawn(async move |this, cx| {
            let file = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.http.token == mine {
                    v.http.parsed = Some(Rc::new(file));
                    v.track_http_caret(cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn http_after_show(&mut self, cx: &mut Context<Self>) {
        if !self.http_supported() {
            return;
        }
        self.refresh_http(cx);
        if self.http.open && self.http.envs_for != self.open {
            self.http.envs_for = self.open.clone();
            self.reload_envs(cx);
        }
    }

    pub(super) fn http_new_file(&mut self) {
        let open = self.http.open;
        self.http = HttpState { open, ..HttpState::default() };
    }

    pub fn reload_envs(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.open.clone().filter(|p| is_http_file(p)) else { return };
        if hub_of(cx).is_none() {
            return;
        }
        self.http.env_token += 1;
        let mine = self.http.env_token;
        let hub = hub(cx);
        let task = cx.background_spawn(async move { load_envs(&*hub, &path) });
        cx.spawn(async move |this, cx| {
            let (public, private) = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.http.env_token != mine {
                    return;
                }
                v.http.public = public;
                v.http.private = private;
                let names = v.http_envs();
                let saved = v.open.as_deref().and_then(|p| prefs_store::try_get(cx).and_then(|pr| remembered(&pr.ccm, p)));
                v.http.env = pick_env(v.http.env.as_deref(), saved.as_deref(), &names);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn send_http(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.http.sending.is_some() {
            return;
        }
        let Some(file) = self.http.parsed.clone() else { return };
        let Some(req) = file.requests.get(index) else { return };
        let vars = env_vars(self.http.public.as_ref(), self.http.private.as_ref(), self.http.env.as_deref());
        let built = build_request(req, &file.vars, &vars, &dynamic);
        if !built.missing.is_empty() {
            self.http.warn = Some((index, built.missing));
            self.http.result = None;
            cx.notify();
            return;
        }
        self.http.seq += 1;
        let id = format!("files-http-{}", self.http.seq);
        self.http.sending = Some((index, id.clone()));
        self.http.warn = None;
        self.http.result = None;
        request(cx, "ccm:http-send", send_args(&built, &id), move |v: &mut FilesView, reply, cx| v.http_done(id, index, reply, cx));
        cx.notify();
    }

    fn http_done(&mut self, id: String, index: usize, reply: Reply, cx: &mut Context<Self>) {
        if self.http.sending.as_ref().map(|s| s.1.as_str()) != Some(id.as_str()) {
            return;
        }
        self.http.sending = None;
        self.http.result = Some((index, parse_outcome(&reply)));
        cx.notify();
    }

    pub fn cancel_http(&mut self, cx: &mut Context<Self>) {
        let Some((_, id)) = self.http.sending.clone() else { return };
        request(cx, "ccm:http-cancel", vec![json!(id)], |_: &mut FilesView, _, _| {});
    }

    pub fn copy_http_body(&mut self, cx: &mut Context<Self>) {
        if let Some((_, HttpOutcome::Reply(r))) = self.http.result.as_ref() {
            cx.write_to_clipboard(ClipboardItem::new_string(r.shown_body()));
        }
    }
}
