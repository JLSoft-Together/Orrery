use super::root::Root;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, ButtonSize};
use crate::vm::adopt::{self, Started, Step};
use crate::vm::channels::{self, ChannelEvent, Reply};
use crate::vm::status::Status;
use crate::vm::tree::session_title;
use gpui::{AnyElement, Context, IntoElement, PromptLevel, Subscription, Window, div, prelude::*};

impl Root {
    pub(super) fn adopt_subscribe(window: &mut Window, cx: &mut Context<Self>) -> Subscription {
        let bus = channels::install_bus(cx);
        cx.subscribe_in(&bus, window, |this, _, ev: &ChannelEvent, window, cx| this.on_adopt_event(ev, window, cx))
    }

    pub fn adopt_sync(&mut self, cx: &mut Context<Self>) {
        channels::request(cx, adopt::CHANNEL, adopt::list_args(), |this: &mut Root, reply, cx| {
            if let Ok(v) = reply
                && adopt::error_of(&v).is_none()
            {
                this.adopt.set_external(channels::list_of(&v, "external"));
                this.push_external(cx);
            }
        });
    }

    fn push_external(&mut self, cx: &mut Context<Self>) {
        let ids = self.adopt.external().clone();
        self.hub.set_external(ids.clone());
        if let Some((inbox, _)) = &self.inbox {
            let ids = ids.clone();
            inbox.update(cx, |v, cx| v.set_external(ids, cx));
        }
        cx.set_global(adopt::ExternalSet(ids.clone()));
        self.workspace.update(cx, |_, cx| cx.notify());
        self.rail.update(cx, |r, cx| r.set_external(ids, cx));
        cx.notify();
    }

    fn adopt_name(&self, terminal_id: &str, fallback: &str, cx: &Context<Self>) -> String {
        let title = self.vm.read(cx).state.terminal(terminal_id).map(session_title).unwrap_or_else(|| fallback.to_owned());
        crate::vm::share::name(cx, &title)
    }

    fn adopt_failed(&mut self, terminal_id: &str, fallback: &str, code: &str, cx: &mut Context<Self>) {
        let name = self.adopt_name(terminal_id, fallback, cx);
        let reason = t(cx, adopt::reason_key(code)).to_string();
        self.note_toast(t_args(cx, "adopt.failed", &[("name", name), ("reason", reason)]).to_string(), cx);
    }

    pub(super) fn os_adopt(&mut self, machine: &str, id: String, window: &mut Window, cx: &mut Context<Self>) {
        crate::window::visibility::reveal(window);
        if machine == crate::vm::machines::LOCAL_ID {
            self.ask_adopt(id, window, cx);
        } else {
            self.open_session(&id, window, cx);
        }
    }

    pub fn ask_adopt(&mut self, terminal_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let hub = channels::hub(cx);
        let args = adopt::start_args(&terminal_id);
        let task = cx.background_spawn(async move { hub.call(adopt::CHANNEL, &args) });
        cx.spawn_in(window, async move |this, cx| {
            let reply = task.await;
            let _ = this.update_in(cx, |r, window, cx| r.adopt_started(&terminal_id, reply, window, cx));
        })
        .detach();
    }

    fn adopt_started(&mut self, terminal_id: &str, reply: Reply, window: &mut Window, cx: &mut Context<Self>) {
        let started = match reply {
            Ok(v) => adopt::parse_started(&v),
            Err(_) => Err("unavailable".to_owned()),
        };
        let s = match started {
            Ok(s) => s,
            Err(code) => return self.adopt_failed(terminal_id, "", &code, cx),
        };
        let name = self.adopt_name(&s.terminal_id, &s.title, cx);
        let (title_key, body_key, ok_key) = s.plan.keys();
        let title = t_args(cx, title_key, &[("name", name)]);
        let body = if s.fresh { format!("{}\n\n{}", t(cx, body_key), t(cx, adopt::FRESH_KEY)) } else { t(cx, body_key).to_string() };
        let (ok, cancel) = (t(cx, ok_key), t(cx, "adopt.cancel"));
        let answer = window.prompt(PromptLevel::Warning, &title, Some(&body), &[ok.as_ref(), cancel.as_ref()], cx);
        cx.spawn(async move |this, cx| {
            if answer.await == Ok(0) {
                let _ = this.update(cx, |r, cx| r.adopt_confirm(s, cx));
            }
        })
        .detach();
    }

    fn adopt_confirm(&mut self, s: Started, cx: &mut Context<Self>) {
        channels::request(cx, adopt::CHANNEL, adopt::confirm_args(&s), move |this: &mut Root, reply, cx| {
            let code = match &reply {
                Ok(v) => adopt::error_of(v),
                Err(_) => Some("unavailable".to_owned()),
            };
            if let Some(code) = code {
                this.adopt_failed(&s.terminal_id, &s.title, &code, cx);
            }
        });
    }

    pub fn cancel_adopt(&mut self, flow: String, cx: &mut Context<Self>) {
        channels::request(cx, adopt::CHANNEL, adopt::cancel_args(&flow), |_: &mut Root, _, _| {});
    }

    fn on_adopt_event(&mut self, ev: &ChannelEvent, window: &mut Window, cx: &mut Context<Self>) {
        if ev.name == adopt::ASK_EVENT {
            if let Some(id) = ev.payload.as_str() {
                self.ask_adopt(id.to_owned(), window, cx);
            }
            return;
        }
        if ev.name != adopt::EVENT {
            return;
        }
        match self.adopt.apply(&ev.payload) {
            Step::None => {}
            Step::External => self.push_external(cx),
            Step::Live => cx.notify(),
            Step::Open(f) => {
                let name = self.adopt_name(&f.terminal_id, &f.title, cx);
                self.push_external(cx);
                match f.launch() {
                    Some(req) => {
                        let old = f.terminal_id.clone();
                        self.workspace.update(cx, |w, cx| {
                            w.close_session(&old, window, cx);
                        });
                        if f.fresh {
                            self.show_page(super::root::Page::Workspace, window, cx);
                            self.workspace.update(cx, |w, cx| w.launch(&req, window, cx));
                        } else {
                            self.resume_session(&req, window, cx);
                        }
                        self.note_toast(t_args(cx, "adopt.done", &[("name", name)]).to_string(), cx);
                    }
                    None => self.adopt_failed(&f.terminal_id, &f.title, "provider", cx),
                }
            }
            Step::Canceled(f) => {
                let name = self.adopt_name(&f.terminal_id, &f.title, cx);
                self.note_toast(t_args(cx, "adopt.canceled", &[("name", name)]).to_string(), cx);
            }
            Step::Failed(f) => {
                let code = f.reason.clone().unwrap_or_default();
                self.adopt_failed(&f.terminal_id, &f.title, &code, cx);
            }
        }
    }

    pub(super) fn adopt_banners(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let flows = self.adopt.live().to_vec();
        flows
            .into_iter()
            .enumerate()
            .map(|(i, f)| {
                let name = self.adopt_name(&f.terminal_id, &f.title, cx);
                let (icon, status) = if f.stage == "asking" { (Icon::Question, Status::Waiting) } else { (Icon::Clock, Status::Working) };
                let text = t_args(cx, f.banner_key(), &[("name", name)]);
                let flow = f.flow.clone();
                kit::banner(icon, status, cx)
                    .debug_selector(|| "banner.adopt".into())
                    .child(kit::status_label(status, t(cx, "adopt.open"), cx))
                    .child(div().flex_1().min_w_0().child(kit::truncate(text)))
                    .when(f.stage != "stopping", |d| {
                        d.child(
                            kit::button_sized(("adopt-cancel", i), None, t(cx, "adopt.cancel"), ButtonKind::Ghost, ButtonSize::Xs, true, cx)
                                .debug_selector(|| "banner.adopt.cancel".into())
                                .on_click(cx.listener(move |this, _, _, cx| this.cancel_adopt(flow.clone(), cx))),
                        )
                    })
                    .into_any_element()
            })
            .collect()
    }
}
