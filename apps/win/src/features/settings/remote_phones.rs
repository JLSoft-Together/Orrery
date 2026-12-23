use super::view::SettingsView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::parts::SettingsPage as Page;
use crate::ui::tokens::{Size, Space};
use crate::vm::remote_model::{Phone, REVOKE, REVOKE_ALL, ROLE, Role, RoleChange, STATUS, phones, role_args, role_change};
use crate::vm::status::Status;
use gpui::{Context, Div, Window, div, prelude::*};
use serde_json::{Value, json};

const RELOAD: &[&str] = &[STATUS];

impl SettingsView {
    pub(super) fn set_phone_role(&mut self, phone: &Phone, to: Role, window: &mut Window, cx: &mut Context<Self>) {
        let id = phone.id.clone();
        match role_change(phone.role, to) {
            RoleChange::Same => {}
            RoleChange::Lower => self.remote_do(ROLE, role_args(&id, to), RELOAD, cx, |_, _, _| {}),
            RoleChange::Raise => {
                let role = t(cx, to.key()).to_string();
                let title = t_args(cx, "remote.role.raiseTitle", &[("name", phone.name.clone()), ("role", role)]);
                let body = t(cx, if to == Role::Full { "remote.role.raiseFull" } else { "remote.role.raiseChat" });
                let ok = t(cx, "remote.role.raiseOk");
                self.confirm(window, cx, title, body, ok, move |this, cx| this.remote_do(ROLE, role_args(&id, to), RELOAD, cx, |_, _, _| {}));
            }
        }
    }

    pub(super) fn revoke_phone(&mut self, phone: &Phone, window: &mut Window, cx: &mut Context<Self>) {
        let id = phone.id.clone();
        let (title, body, ok) = (t_args(cx, "set.remote.revokeTitle", &[("name", phone.name.clone())]), t(cx, "set.remote.revokeBody"), t(cx, "set.remote.revoke"));
        self.confirm(window, cx, title, body, ok, move |this, cx| this.remote_do(REVOKE, vec![json!(id)], RELOAD, cx, |_, _, _| {}));
    }

    pub(super) fn revoke_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (title, body, ok) = (t(cx, "remote.revokeAll.title"), t(cx, "remote.revokeAll.body"), t(cx, "remote.revokeAll.ok"));
        self.confirm(window, cx, title, body, ok, |this, cx| this.remote_do(REVOKE_ALL, Vec::new(), &[STATUS, crate::vm::remote_share::GUEST], cx, |this, _, _| this.remote.created = None));
    }

    fn role_picker(&self, i: usize, phone: &Phone, cx: &mut Context<Self>) -> Div {
        let mut seg = kit::segmented(cx);
        for (j, role) in Role::ALL.into_iter().enumerate() {
            let p = phone.clone();
            let on = phone.role == role;
            let enabled = !self.remote_busy() && !phone.revoking;
            let mut s = kit::segment(("w10-role", i * 3 + j), t(cx, role.key()), on, cx);
            if enabled && !on {
                s = s.on_click(cx.listener(move |this, _, window, cx| this.set_phone_role(&p, role, window, cx)));
            }
            seg = seg.child(s);
        }
        seg
    }

    fn phone_row(&self, i: usize, phone: &Phone, cx: &mut Context<Self>) -> Div {
        let (st, label) = if phone.revoking {
            (Status::Waiting, "remote.phone.revoking")
        } else if phone.connected {
            (Status::Working, "set.remote.connected")
        } else {
            (Status::Idle, "set.remote.idle")
        };
        let p = phone.clone();
        let revoke = kit::button(("w10-revoke", i), Some(Icon::Trash), t(cx, "set.remote.revoke"), ButtonKind::Danger, !self.remote_busy() && !phone.revoking, cx)
            .on_click(cx.listener(move |this, _, window, cx| this.revoke_phone(&p, window, cx)));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Space::MD)
            .min_h(Page::ROW_MIN_H)
            .py(Page::ROW_PAD_Y)
            .when(i > 0, |d| d.border_t_1().border_color(theme(cx).line))
            .child(kit::icon(Icon::Phone, Tone::Secondary, cx))
            .child(self.phone_name_cell(i, phone, kit::status_label(st, t(cx, label), cx), cx))
            .when(!self.renaming(phone), |d| d.child(self.role_picker(i, phone, cx)).child(self.phone_tools(i, phone, cx)).child(revoke))
    }

    pub(super) fn remote_phones(&self, v: &Value, cx: &mut Context<Self>) -> Div {
        let list = phones(v);
        let col = super::look::stack();
        if list.is_empty() {
            let pair = kit::button("k1-empty-pair", Some(Icon::Phone), t(cx, "k1.card.phone.pair"), ButtonKind::Primary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(super::view::SettingsEvent::PairPhone)));
            return col.child(kit::empty_state(Icon::Phone, t(cx, "set.remote.emptyTitle"), t(cx, "set.remote.emptyBody"), cx).h(Size::OVERVIEW_H)).child(div().flex().justify_center().child(pair));
        }
        let mut card = super::look::card(cx);
        for (i, p) in list.iter().enumerate() {
            card = card.child(self.phone_row(i, p, cx)).children(self.phone_check(p, cx));
        }
        let pair = kit::button("k1-phone-new", Some(Icon::Plus), t(cx, "k1.phone.qr"), ButtonKind::Primary, true, cx)
            .debug_selector(|| "k1-phone-new".into())
            .on_click(cx.listener(|_, _, _, cx| cx.emit(super::view::SettingsEvent::PairPhone)));
        card = card.child(super::look::cell(list.len(), cx).child(kit::setting_row(t(cx, "k1.phone.new"), None, pair, cx).w_full().min_w_0()));
        let all = kit::button("w10-revoke-all", Some(Icon::Trash), t(cx, "remote.revokeAll.button"), ButtonKind::Ghost, !self.remote_busy(), cx)
            .on_click(cx.listener(|this, _, window, cx| this.revoke_all(window, cx)));
        let foot = div().flex().flex_wrap().items_center().gap(Space::MD).child(div().flex_1().child(kit::caption(t(cx, "remote.role.hint"), cx))).child(all);
        self.flash_row("remoteDevices", col.child(card).child(foot), cx)
    }
}
