use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, FieldSize, TextInput};
use crate::ui::tokens::Space;
use crate::vm::remote_guard::{self as rg, AWAKE, CHECK, Check, CidrError, PUSH_REMOVE, PUSH_SETUP, Probe, RENAME};
use crate::vm::remote_model::{Phone, STATUS};
use crate::vm::remote_share::{PUSH, RELAY};
use gpui::{AppContext, Context, Div, Entity, PathPromptOptions, SharedString, Window, div, prelude::*};
use serde_json::{Value, json};
use std::path::PathBuf;

pub struct RemoteTools {
    pub(super) trust: Entity<TextInput>,
    pub(super) block: Entity<TextInput>,
    pub(super) rename: Entity<TextInput>,
    pub(super) renaming: Option<String>,
    pub(super) ttl: usize,
    pub(super) trust_err: Option<CidrError>,
    pub(super) block_err: Option<CidrError>,
    pub(super) checks: Vec<(String, Check)>,
}

fn input(placeholder: &str, name: &'static str, cx: &mut Context<SettingsView>) -> Entity<TextInput> {
    cx.new(|cx| TextInput::new(t(cx, placeholder), None, cx).named(name).framed(FieldSize::Md))
}

impl RemoteTools {
    pub fn new(cx: &mut Context<SettingsView>) -> RemoteTools {
        RemoteTools {
            trust: input("remote.trust.hint", "w10-trust-input", cx),
            block: input("remote.manual.hint", "w10-block-input", cx),
            rename: input("remote.rename.hint", "w10-rename-input", cx),
            renaming: None,
            ttl: 0,
            trust_err: None,
            block_err: None,
            checks: Vec::new(),
        }
    }

    pub fn ttl(&self) -> Option<u64> {
        rg::BLOCK_TTLS[self.ttl.min(rg::BLOCK_TTLS.len() - 1)]
    }

    pub fn check_of(&self, id: &str) -> Option<&Check> {
        self.checks.iter().find(|(d, _)| d == id).map(|(_, c)| c)
    }
}

impl SettingsView {
    pub fn remote_tools(&self) -> &RemoteTools {
        &self.remote_tools
    }

    pub fn start_rename(&mut self, phone: &Phone, cx: &mut Context<Self>) {
        self.remote_tools.renaming = Some(phone.id.clone());
        let name = phone.name.clone();
        self.remote_tools.rename.update(cx, |i, cx| i.set_text(&name, cx));
        cx.notify();
    }

    pub fn cancel_rename(&mut self, cx: &mut Context<Self>) {
        self.remote_tools.renaming = None;
        self.remote_tools.rename.update(cx, |i, cx| i.clear(cx));
        cx.notify();
    }

    pub fn save_rename(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.remote_tools.renaming.clone() else { return };
        let typed = self.remote_tools.rename.read(cx).text().to_owned();
        self.remote_do(RENAME, rg::rename_args(&id, &typed), &[STATUS], cx, |this, v, cx| {
            if super::remote_act::fail_code(v).is_none() {
                this.cancel_rename(cx);
            }
        });
    }

    pub fn check_phone(&mut self, id: &str, cx: &mut Context<Self>) {
        let key = id.to_owned();
        self.remote_tools.checks.retain(|(d, _)| d != &key);
        self.remote_do(CHECK, vec![json!(id)], &[], cx, move |this, v, _| {
            match rg::parse_check(v) {
                Some(c) => this.remote_tools.checks.push((key, c)),
                None => this.remote.failed = Some("device".to_owned()),
            }
        });
    }

    pub fn set_keep_awake(&mut self, on: bool, cx: &mut Context<Self>) {
        self.remote_do(AWAKE, vec![json!(on)], &[], cx, |this, v, cx| {
            if v.get("devices").is_some() {
                this.remote_store(STATUS, v.clone(), cx);
            }
        });
    }

    pub fn push_setup_pick(&mut self, cx: &mut Context<Self>) {
        if self.remote_busy() {
            return;
        }
        let first = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some(t(cx, "remote.pushSetup.pickGs")) });
        let second_title = t(cx, "remote.pushSetup.pickSa");
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut gs))) = first.await else { return };
            let Some(gs) = gs.pop() else { return };
            let Ok(second) = this.update(cx, |_, cx| cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some(second_title) })) else { return };
            let Ok(Ok(Some(mut sa))) = second.await else { return };
            let Some(sa) = sa.pop() else { return };
            let _ = this.update(cx, |v, cx| v.push_setup_from(gs, sa, cx));
        })
        .detach();
    }

    pub fn push_setup_from(&mut self, gs: PathBuf, sa: PathBuf, cx: &mut Context<Self>) {
        if self.remote_busy() {
            return;
        }
        self.remote.busy = Some(PUSH_SETUP);
        self.remote.failed = None;
        cx.notify();
        let read = cx.background_spawn(async move { rg::push_files(&gs, &sa) });
        cx.spawn(async move |this, cx| {
            let files = read.await;
            let _ = this.update(cx, |v, cx| {
                v.remote.busy = None;
                match files {
                    Ok(args) => v.remote_do(PUSH_SETUP, args, &[PUSH, STATUS], cx, |_, _, _| {}),
                    Err(e) => {
                        v.remote.failed = Some(e.code().to_owned());
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub fn push_remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (title, body, ok) = (t(cx, "remote.pushSetup.removeTitle"), t(cx, "remote.pushSetup.removeBody"), t(cx, "remote.pushSetup.remove"));
        self.confirm(window, cx, title, body, ok, |this, cx| this.remote_do(PUSH_REMOVE, Vec::new(), &[PUSH, STATUS], cx, |_, _, _| {}));
    }

    pub fn relay_delete_worker(&mut self, cx: &mut Context<Self>) {
        self.remote_do("ccm:remote-relay-remove", vec![json!({ "deleteWorker": true })], &[RELAY, STATUS], cx, |this, _, _| {
            if this.remote.failed.as_deref() == Some("cancelled") {
                this.remote.failed = None;
            }
        });
    }

    pub(super) fn push_setup_buttons(&self, configured: bool, cx: &mut Context<Self>) -> Div {
        let idle = !self.remote_busy();
        let label = if configured { "remote.pushSetup.replace" } else { "remote.pushSetup.button" };
        let mut row = div().flex().flex_wrap().gap(Space::SM).child(
            kit::button("w10-push-setup", Some(Icon::Upload), t(cx, label), ButtonKind::Secondary, idle, cx).on_click(cx.listener(|this, _, _, cx| this.push_setup_pick(cx))),
        );
        if configured {
            row = row.child(kit::button("w10-push-remove", Some(Icon::Trash), t(cx, "remote.pushSetup.remove"), ButtonKind::Ghost, idle, cx).on_click(cx.listener(|this, _, window, cx| this.push_remove(window, cx))));
        }
        row
    }

    pub(super) fn keep_awake_row(&self, status: &Value, cx: &mut Context<Self>) -> Div {
        let on = crate::vm::channels::bool_of(status, "keepAwake");
        let sw = kit::switch("w10-keep-awake", on, !self.remote_busy(), cx).on_click(cx.listener(move |this, _, _, cx| this.set_keep_awake(!on, cx)));
        kit::setting_row(t(cx, "remote.awake.title"), Some(t(cx, "remote.awake.hint")), sw, cx)
    }

    pub(super) fn renaming(&self, phone: &Phone) -> bool {
        self.remote_tools.renaming.as_deref() == Some(phone.id.as_str())
    }

    pub(super) fn phone_name_cell(&self, i: usize, phone: &Phone, status: Div, cx: &mut Context<Self>) -> Div {
        if self.renaming(phone) {
            let idle = !self.remote_busy();
            return div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(Space::SM)
                .child(div().flex_1().min_w_0().child(self.remote_tools.rename.clone()))
                .child(kit::button("w10-rename-save", Some(Icon::Check), t(cx, "remote.rename.save"), ButtonKind::Primary, idle, cx).on_click(cx.listener(|this, _, _, cx| this.save_rename(cx))))
                .child(kit::button("w10-rename-cancel", None, t(cx, "set.cancel"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_rename(cx))));
        }
        let name = SharedString::from(phone.name.clone());
        let sub = div().flex().items_center().gap(Space::MD).child(kit::caption(SharedString::from(phone.platform.clone()), cx)).child(status);
        div()
            .debug_selector(move || format!("w10-phone-name-{i}"))
            .flex_1()
            .min_w(crate::ui::tokens::parts::SettingsPage::PHONE_NAME_MIN)
            .flex()
            .flex_col()
            .child(div().id(("w10-phone-name", i)).flex().min_w_0().child(kit::truncate(name.clone())).tooltip(kit::tip(name)))
            .child(sub)
    }

    pub(super) fn phone_tools(&self, i: usize, phone: &Phone, cx: &mut Context<Self>) -> Div {
        let idle = !self.remote_busy() && !phone.revoking;
        let (p, id) = (phone.clone(), phone.id.clone());
        div()
            .flex()
            .gap(Space::XS)
            .when(!idle, |d| d.opacity(0.5))
            .child(kit::icon_button(("w10-rename", i), Icon::Edit, cx).tooltip(kit::tip(t(cx, "remote.rename.button"))).when(idle, |d| d.on_click(cx.listener(move |this, _, _, cx| this.start_rename(&p, cx)))))
            .child(kit::icon_button(("w10-check", i), Icon::Refresh, cx).tooltip(kit::tip(t(cx, "remote.check.button"))).when(idle, |d| d.on_click(cx.listener(move |this, _, _, cx| this.check_phone(&id, cx)))))
    }

    fn probe_label(&self, name: &str, p: &Probe, cx: &mut Context<Self>) -> Div {
        let mut text = t(cx, p.key).to_string();
        if let Some(ms) = p.ms {
            text = t_args(cx, "remote.check.ms", &[("n", ms.to_string())]).to_string();
        }
        if let Some(code) = &p.code {
            text = format!("{text}: {code}");
        }
        div().flex().items_center().gap(Space::XS).child(kit::caption(t(cx, name), cx)).child(kit::status_label(p.status, SharedString::from(text), cx))
    }

    pub(super) fn phone_check(&self, phone: &Phone, cx: &mut Context<Self>) -> Option<Div> {
        let c = self.remote_tools.check_of(&phone.id)?.clone();
        Some(
            div()
                .flex()
                .flex_wrap()
                .gap(Space::MD)
                .pb(Space::SM)
                .child(self.probe_label("remote.check.lan", &c.lan, cx))
                .child(self.probe_label("remote.check.relay", &c.relay, cx))
                .child(self.probe_label("remote.check.push", &c.push, cx)),
        )
    }
}

#[cfg(test)]
#[path = "remote_tools_flows.rs"]
mod flows;
