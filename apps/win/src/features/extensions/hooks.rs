use super::view::{ExtensionsView, card, group};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::channels::Load;
use crate::vm::extensions::{HookView, Ran};
use crate::vm::status::Status;
use gpui::{Context, Div, SharedString, div, prelude::*};

impl ExtensionsView {
    fn hook_row(&self, h: &HookView, cx: &mut Context<Self>) -> Div {
        let busy = self.busy.as_deref() == Some(h.id.as_str());
        let mut tags = div().flex().items_center().gap(Space::SM).flex_wrap().child(kit::tag(SharedString::from(h.event.clone()), cx));
        if let Some(m) = &h.matcher {
            tags = tags.child(kit::tag(SharedString::from(m.clone()), cx));
        }
        tags = tags.child(kit::tag(t(cx, &format!("w6.ext.source.{}", h.source)), cx));
        if let Some(p) = &h.plugin {
            tags = tags.child(kit::tag(SharedString::from(p.clone()), cx));
        }
        if h.orrery {
            tags = tags.child(kit::tag(t(cx, "w6.ext.orrery"), cx));
        }
        let text = div().flex_1().min_w_0().flex().flex_col().gap(Space::XS).child(tags).child(kit::mono(SharedString::from(h.text.clone()), Tone::Secondary, cx).text_ellipsis().overflow_hidden());
        let id = h.id.clone();
        let on = h.enabled;
        let mut ctl = div().flex_none().flex().items_center().gap(Space::MD);
        if h.testable {
            let tid = h.id.clone();
            ctl = ctl.child(kit::button(SharedString::from(format!("hook-test-{}", h.id)), Some(Icon::Play), t(cx, "w6.ext.test"), ButtonKind::Secondary, !busy, cx).on_click(cx.listener(move |this, _, _, cx| this.test_hook(&tid, cx))));
        }
        if h.toggleable {
            ctl = ctl.child(kit::switch(SharedString::from(format!("hook-toggle-{}", h.id)), on, !busy, cx).on_click(cx.listener(move |this, _, _, cx| this.toggle_hook(&id, !on, cx))));
        } else {
            ctl = ctl.child(kit::caption(t(cx, if on { "w6.ext.on" } else { "w6.ext.off" }), cx));
        }
        let mut row = div().flex().flex_col().gap(Space::SM).child(div().flex().items_center().gap(Space::XL).child(text).child(ctl));
        if let Some((rid, res)) = &self.ran
            && *rid == h.id
        {
            row = row.child(ran_view(res, cx));
        }
        row
    }

    pub(super) fn hooks_group(&self, cx: &mut Context<Self>) -> Div {
        let head = group(t(cx, "w6.ext.hooks"), cx);
        let reload = kit::button("ext-reload", Some(Icon::Refresh), t(cx, "w6.ext.reload"), ButtonKind::Secondary, !self.hooks.is_loading(), cx).on_click(cx.listener(|this, _, _, cx| this.reload(cx)));
        match &self.hooks {
            Load::Idle | Load::Loading => head.child(kit::shimmer(2, cx)),
            Load::Failed(e) => head.child(kit::notice(t_args(cx, e.key(), &[("detail", e.detail())]), cx)),
            Load::Ready(Err(e)) => head.child(kit::notice(t(cx, &e.key()), cx)),
            Load::Ready(Ok(m)) => {
                let mut out = head.child(div().flex().items_center().gap(Space::XL).child(kit::caption(t(cx, "w6.ext.hooksHint"), cx).flex_1()).child(reload));
                let scope = match &self.project {
                    Some(p) => t_args(cx, "w6.ext.hooksProject", &[("path", p.clone())]),
                    None => t(cx, "w6.ext.hooksNoProject"),
                };
                out = out.child(kit::caption(scope, cx));
                if m.disable_all {
                    out = out.child(kit::notice(t(cx, "w6.ext.disableAll"), cx));
                }
                for src in &m.unreadable {
                    out = out.child(kit::notice(t_args(cx, "w6.ext.unreadable", &[("source", t(cx, &format!("w6.ext.source.{src}")).to_string())]), cx));
                }
                if m.rows.is_empty() {
                    return out.child(kit::caption(t(cx, "w6.ext.hooksEmpty"), cx));
                }
                let rows = m.rows.iter().map(|h| self.hook_row(h, cx)).collect();
                out.child(card(rows, cx))
            }
        }
    }
}

fn ran_view(res: &Result<Ran, crate::vm::extensions::ExtError>, cx: &mut Context<ExtensionsView>) -> Div {
    match res {
        Err(e) => kit::notice(t(cx, &e.key()), cx),
        Ok(r) => {
            let (icon, tone, key) = match (r.ok, r.timed_out) {
                (_, true) => (Icon::Error, Tone::Status(Status::Error), "w6.ext.ran.timeout"),
                (true, _) => (Icon::Check, Tone::Status(Status::Done), "w6.ext.ran.ok"),
                _ => (Icon::Error, Tone::Status(Status::Error), "w6.ext.ran.failed"),
            };
            let label = t_args(cx, key, &[("code", r.code.map_or_else(|| "-".to_owned(), |c| c.to_string())), ("ms", r.ms.to_string())]);
            let mut col = div().flex().flex_col().gap(Space::SM).child(div().flex().items_center().gap(Space::SM).child(kit::icon(icon, tone, cx)).child(kit::caption(label, cx)));
            if !r.output.is_empty() {
                col = col.child(kit::code_block(SharedString::from(r.output.clone()), cx));
            }
            if r.truncated {
                col = col.child(kit::caption(t(cx, "w6.ext.ran.truncated"), cx));
            }
            col
        }
    }
}
