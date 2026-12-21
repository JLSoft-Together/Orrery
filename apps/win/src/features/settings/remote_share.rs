use super::data::{card_of, label_value};
use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::remote_model::now_secs;
use crate::vm::remote_share::{Apk, Created, GUEST, GuestLink, INSTALL, RELAY, Relay, SharePane, TTL_PRESETS, created_of, guest_create, guest_links, guest_revoke, install_links, install_op, megabytes, ttl_key};
use gpui::{App, ClipboardItem, Context, Div, SharedString, Window, div, prelude::*};
use serde_json::Value;

fn ttl_text(ttl: u64, cx: &App) -> SharedString {
    let (key, n) = ttl_key(ttl);
    t_args(cx, key, &[("n", n.to_string())])
}

fn left(exp: u64, now: u64, cx: &App) -> SharedString {
    ttl_text(exp.saturating_sub(now).max(60), cx)
}

impl SettingsView {
    pub(super) fn share_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(args) = guest_create(&self.remote.picked, self.remote.ttl()) else { return };
        let title = t_args(cx, "remote.share.createTitle", &[("count", self.remote.picked.len().to_string()), ("ttl", ttl_text(self.remote.ttl(), cx).to_string())]);
        let (body, ok) = (t(cx, "remote.share.createBody"), t(cx, "remote.share.create"));
        self.confirm(window, cx, title, body, ok, move |this, cx| {
            this.remote_do(GUEST, args, &[], cx, |this, v, cx| {
                this.remote.created = created_of(v);
                if this.remote.created.is_some() {
                    this.remote.picked.clear();
                }
                this.remote_store(GUEST, v.clone(), cx);
            });
        });
    }

    fn share_revoke(&mut self, link: &GuestLink, window: &mut Window, cx: &mut Context<Self>) {
        let id = link.id.clone();
        let (title, body, ok) = (t(cx, "remote.share.revokeTitle"), t(cx, "remote.share.revokeBody"), t(cx, "remote.share.revoke"));
        self.confirm(window, cx, title, body, ok, move |this, cx| {
            this.remote_do(GUEST, guest_revoke(&id), &[GUEST], cx, move |this, _, _| {
                if this.remote.created.as_ref().is_some_and(|c| c.id == id) {
                    this.remote.created = None;
                }
            });
        });
    }

    fn share_links(&self, links: &[GuestLink], now: u64, cx: &mut Context<Self>) -> Vec<Div> {
        links
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let st = l.state(now);
                let link = l.clone();
                let detail = t_args(cx, "remote.share.linkDetail", &[("count", l.panes.to_string()), ("left", left(l.exp, now, cx).to_string())]);
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Space::MD)
                    .child(kit::status_label(st.status(), t(cx, st.key()), cx))
                    .child(div().flex_1().min_w_0().child(kit::caption(detail, cx)))
                    .child(
                        kit::button(("w10-guest-revoke", i), Some(Icon::Trash), t(cx, "remote.share.revoke"), ButtonKind::Danger, !self.remote_busy(), cx)
                            .on_click(cx.listener(move |this, _, window, cx| this.share_revoke(&link, window, cx))),
                    )
            })
            .collect()
    }

    fn share_form(&self, list: &[SharePane], cx: &mut Context<Self>) -> Vec<Div> {
        if list.is_empty() {
            return vec![kit::caption(t(cx, "remote.share.noPanes"), cx)];
        }
        let mut out = vec![kit::caption(t(cx, "remote.share.pick"), cx)];
        for (i, p) in list.iter().enumerate() {
            let key = p.key.clone();
            let on = self.remote.picked.contains(&p.key);
            let label = if p.title.is_empty() { p.agent.clone() } else { format!("{}, {}", p.agent, p.title) };
            out.push(
                div().child(
                    div()
                    .id(("w10-share-pane", i))
                    .flex()
                    .items_center()
                    .gap(Space::SM)
                    .cursor_pointer()
                    .child(kit::checkbox(("w10-share-check", i), on, true, cx))
                    .child(div().min_w_0().child(kit::truncate(SharedString::from(label))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.remote.toggle_pane(&key);
                        cx.notify();
                    })),
                ),
            );
        }
        let mut seg = kit::segmented(cx);
        for (i, ttl) in TTL_PRESETS.into_iter().enumerate() {
            seg = seg.child(kit::segment(("w10-share-ttl", i), ttl_text(ttl, cx), self.remote.ttl() == ttl, cx).on_click(cx.listener(move |this, _, _, cx| {
                this.remote.ttl = ttl;
                cx.notify();
            })));
        }
        let can = !self.remote_busy() && guest_create(&self.remote.picked, self.remote.ttl()).is_some();
        let create = kit::button("w10-share-create", Some(Icon::Link), t(cx, "remote.share.create"), ButtonKind::Primary, can, cx).on_click(cx.listener(|this, _, window, cx| this.share_create(window, cx)));
        out.push(div().flex().flex_wrap().items_center().gap(Space::MD).child(kit::caption(t(cx, "remote.share.ttl"), cx)).child(seg).child(create));
        out
    }

    pub(super) fn remote_share(&self, cx: &mut Context<Self>) -> Div {
        let col = super::look::group(t(cx, "remote.share.title"), cx);
        let load = self.data(GUEST).clone();
        if let Some(s) = super::data::state_line(&load, cx) {
            return col.child(s);
        }
        let relay = Relay::parse(self.value(RELAY).unwrap_or(&Value::Null));
        let now = now_secs();
        let mut rows = vec![kit::caption(t(cx, "remote.share.hint"), cx)];
        if !relay.on() {
            rows.push(kit::notice(t(cx, "remote.share.needRelay"), cx));
        }
        if let Some(Created { url, exp, .. }) = self.remote.created.clone().filter(|c| c.exp > now) {
            let copy = kit::button("w10-share-copy", Some(Icon::Copy), t(cx, "remote.share.copy"), ButtonKind::Secondary, true, cx).on_click(cx.listener(move |_, _, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(url.clone()))));
            rows.push(kit::setting_row(t(cx, "remote.share.created"), Some(t_args(cx, "remote.share.createdHint", &[("left", left(exp, now, cx).to_string())])), copy, cx));
        }
        rows.extend(self.share_links(&guest_links(load.ready().unwrap_or(&Value::Null)), now, cx));
        if relay.on() {
            rows.extend(self.share_form(&self.remote.panes.clone(), cx));
        }
        self.flash_row("remoteShare", col.child(card_of(rows, cx)), cx)
    }

    pub(super) fn apk_start(&mut self, cx: &mut Context<Self>) {
        self.remote_do(INSTALL, install_op("start"), &[], cx, |this, v, _| {
            let links = install_links(v);
            let exp = v.get("exp").and_then(Value::as_f64).unwrap_or(0.0) as u64;
            this.remote.install = (!links.is_empty()).then_some((links, exp));
        });
    }

    pub(super) fn apk_stop(&mut self, cx: &mut Context<Self>) {
        self.remote.install = None;
        self.remote_do(INSTALL, install_op("stop"), &[], cx, |_, _, _| {});
    }

    fn apk_buttons(&self, apk: &Apk, live: bool, cx: &mut Context<Self>) -> Div {
        let idle = !self.remote_busy();
        let pick = kit::button("w10-apk-pick", Some(Icon::FolderOpen), t(cx, "remote.apk.pick"), ButtonKind::Secondary, idle, cx)
            .on_click(cx.listener(|this, _, _, cx| this.remote_do(INSTALL, install_op("pick"), &[INSTALL], cx, |_, _, _| {})));
        let mut row = div().flex().flex_wrap().gap(Space::SM).child(pick);
        if apk.source.as_deref() == Some("custom") || apk.missing {
            row = row.child(
                kit::button("w10-apk-clear", Some(Icon::Undo), t(cx, "remote.apk.clear"), ButtonKind::Ghost, idle, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.remote_do(INSTALL, install_op("clear"), &[INSTALL], cx, |_, _, _| {}))),
            );
        }
        if live {
            return row.child(kit::button("w10-apk-stop", Some(Icon::Stop), t(cx, "remote.apk.stop"), ButtonKind::Danger, idle, cx).on_click(cx.listener(|this, _, _, cx| this.apk_stop(cx))));
        }
        row.child(
            kit::button("w10-apk-start", Some(Icon::Upload), t(cx, "remote.apk.start"), ButtonKind::Primary, idle && apk.name.is_some() && apk.running, cx)
                .on_click(cx.listener(|this, _, _, cx| this.apk_start(cx))),
        )
    }

    pub(super) fn remote_apk(&self, cx: &mut Context<Self>) -> Div {
        let col = super::look::group(t(cx, "remote.apk.title"), cx);
        let load = self.data(INSTALL).clone();
        if let Some(s) = super::data::state_line(&load, cx) {
            return col.child(s);
        }
        let apk = Apk::parse(load.ready().unwrap_or(&Value::Null));
        let now = now_secs();
        let file = match &apk.name {
            Some(n) => format!("{n}, {}", megabytes(apk.size)),
            None => t(cx, "remote.apk.none").to_string(),
        };
        let mut rows = vec![label_value(t(cx, "remote.apk.file"), file, cx)];
        if !apk.version.is_empty() {
            rows.push(label_value(t(cx, "remote.apk.version"), apk.version.clone(), cx));
        }
        if let Some(s) = &apk.source {
            rows.push(label_value(t(cx, "remote.apk.source"), t(cx, &format!("remote.apk.src.{s}")).to_string(), cx));
        }
        if apk.missing {
            rows.push(kit::notice(t(cx, "remote.apk.missing"), cx));
        }
        if !apk.running {
            rows.push(kit::caption(t(cx, "remote.apk.needOn"), cx));
        }
        let live = self.remote.install.clone().filter(|(_, e)| *e > now);
        if let Some((links, exp)) = &live {
            rows.push(kit::caption(t_args(cx, "remote.apk.live", &[("left", left(*exp, now, cx).to_string())]), cx));
            rows.extend(links.first().and_then(|l| kit::qr(l, cx)));
            for l in links {
                rows.push(kit::mono(SharedString::from(l.clone()), Tone::Secondary, cx));
            }
        }
        rows.push(self.apk_buttons(&apk, live.is_some(), cx));
        self.flash_row("remoteApk", col.child(card_of(rows, cx)), cx)
    }
}
