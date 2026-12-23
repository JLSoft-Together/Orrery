use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::Space;
use crate::ui::tokens::parts::SettingsPage as Page;
use crate::vm::remote_model::{AccessRow, Block, GUARD, LOG_MAX, STATUS, access_rows, age, blocks, now_secs, unblock_args, via_key, why_key};
use gpui::{App, Context, Div, SharedString, Window, div, prelude::*};

const RELOAD: &[&str] = &[GUARD, STATUS];
pub(super) const LOG_SHORT: usize = 5;

fn ago(now: u64, at: u64, cx: &App) -> SharedString {
    let (key, n) = age(now, at);
    t_args(cx, key, &[("n", n.to_string())])
}

fn row_frame(i: usize, cx: &App) -> Div {
    div().flex().flex_wrap().items_center().gap(Space::MD).min_h(Page::ROW_MIN_H).py(Page::ROW_PAD_Y).when(i > 0, |d| d.border_t_1().border_color(theme(cx).line))
}

impl SettingsView {
    pub(super) fn not_me(&mut self, row: &AccessRow, window: &mut Window, cx: &mut Context<Self>) {
        let Some(args) = row.not_me_args() else { return };
        let title = t_args(cx, "remote.log.notMeTitle", &[("who", row.who().to_owned())]);
        let (body, ok) = (t(cx, "remote.log.notMeBody"), t(cx, "remote.log.notMe"));
        self.confirm(window, cx, title, body, ok, move |this, cx| this.remote_do(GUARD, args, RELOAD, cx, |_, _, _| {}));
    }

    fn unblock(&mut self, block: &Block, window: &mut Window, cx: &mut Context<Self>) {
        let key = block.key.clone();
        let title = t_args(cx, "remote.block.unblockTitle", &[("key", key.clone())]);
        let (body, ok) = (t(cx, "remote.block.unblockBody"), t(cx, "remote.block.unblock"));
        self.confirm(window, cx, title, body, ok, move |this, cx| this.remote_do(GUARD, unblock_args(&key), RELOAD, cx, |_, _, _| {}));
    }

    fn access_row(&self, i: usize, row: &AccessRow, now: u64, cx: &mut Context<Self>) -> Div {
        let mut meta = vec![t(cx, &via_key(&row.via)).to_string(), row.ip.clone()];
        meta.extend(row.country.clone());
        if !row.why.is_empty() {
            meta.push(t(cx, &why_key(&row.why)).to_string());
        }
        let mut name = row.who().to_owned();
        if row.n > 1 {
            name = t_args(cx, "remote.log.repeat", &[("who", name), ("n", row.n.to_string())]).to_string();
        }
        let r = row.clone();
        let mut line = row_frame(i, cx)
            .debug_selector(move || format!("w10-log-{i}"))
            .child(kit::status_label(row.result.status(), t(cx, row.result.key()), cx))
            .child(div().flex_1().min_w_0().flex().flex_col().child(kit::truncate(SharedString::from(name))).child(kit::caption(SharedString::from(meta.into_iter().filter(|m| !m.is_empty()).collect::<Vec<_>>().join(", ")), cx)))
            .child(kit::caption(ago(now, row.at, cx), cx));
        if row.not_me_args().is_some() {
            line = line.child(
                kit::button(("w10-notme", i), Some(Icon::Shield), t(cx, "remote.log.notMe"), ButtonKind::Ghost, !self.remote_busy(), cx)
                    .on_click(cx.listener(move |this, _, window, cx| this.not_me(&r, window, cx))),
            );
        }
        line
    }

    fn block_row(&self, i: usize, b: &Block, now: u64, cx: &mut Context<Self>) -> Div {
        let until = match b.until {
            Some(u) if u > now => t_args(cx, "remote.block.until", &[("n", (u.saturating_sub(now) / 60).max(1).to_string())]),
            Some(_) => t(cx, "remote.block.ending"),
            None => t(cx, "remote.block.forever"),
        };
        let blk = b.clone();
        row_frame(i, cx)
            .child(kit::status_label(crate::vm::status::Status::Error, t(cx, "remote.log.result.blocked"), cx))
            .child(div().flex_1().min_w_0().flex().flex_col().child(kit::mono(SharedString::from(b.key.clone()), Tone::Primary, cx)).child(kit::caption(SharedString::from(format!("{}, {}, {}", t(cx, &via_key(&b.source)), t(cx, &why_key(&b.why)), b.count)), cx)))
            .child(kit::caption(until, cx))
            .child(
                kit::button(("w10-unblock", i), None, t(cx, "remote.block.unblock"), ButtonKind::Secondary, !self.remote_busy(), cx)
                    .on_click(cx.listener(move |this, _, window, cx| this.unblock(&blk, window, cx))),
            )
    }

    pub(super) fn remote_access(&self, cx: &mut Context<Self>) -> Div {
        let col = super::look::group(t(cx, "remote.log.title"), cx);
        let load = self.data(GUARD).clone();
        if let Some(s) = super::data::state_line(&load, cx) {
            return col.child(s);
        }
        let v = load.ready().cloned().unwrap_or_default();
        let now = now_secs();
        let mut col = col;
        let bl = blocks(&v);
        if !bl.is_empty() {
            let mut card = super::look::card(cx);
            for (i, b) in bl.iter().enumerate() {
                card = card.child(self.block_row(i, b, now, cx));
            }
            col = col.child(kit::caption(t(cx, "remote.block.title"), cx)).child(card);
        }
        let rows = access_rows(&v, LOG_MAX);
        if rows.is_empty() {
            return col.child(kit::caption(t(cx, "remote.log.empty"), cx));
        }
        let mut card = super::look::card(cx);
        let all = self.remote.log_all;
        let shown = if all { rows.len() } else { rows.len().min(LOG_SHORT) };
        for (i, r) in rows.iter().take(shown).enumerate() {
            card = card.child(self.access_row(i, r, now, cx));
        }
        let toggle = (rows.len() > LOG_SHORT).then(|| {
            let (icon, label) = if all { (Icon::ChevronUp, t(cx, "remote.log.less")) } else { (Icon::ChevronDown, t_args(cx, "remote.log.all", &[("n", rows.len().to_string())])) };
            kit::button("w10-log-all", Some(icon), label, ButtonKind::Ghost, true, cx).debug_selector(|| "w10-log-all".into()).on_click(cx.listener(|this, _, _, cx| {
                this.remote.log_all = !this.remote.log_all;
                cx.notify();
            }))
        });
        let foot = div().flex().flex_wrap().items_center().gap(Space::MD).child(div().flex_1().child(kit::caption(t(cx, "remote.log.hint"), cx))).children(toggle);
        self.flash_row("remoteLog", col.child(card).child(foot), cx)
    }
}
