use super::view::DevicesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::tokens::Space;
use crate::vm::devices::AdbDevice;
use crate::vm::devices_conn::{RowAction, row_actions};
use gpui::{AnyElement, Context, Div, IntoElement, KeyDownEvent, SharedString, div, prelude::*};

fn action_icon(a: RowAction) -> Icon {
    match a {
        RowAction::ToWifi => Icon::Globe,
        RowAction::Disconnect => Icon::Plug,
        RowAction::Reconnect => Icon::Refresh,
        RowAction::Forget => Icon::Trash,
    }
}

impl DevicesView {
    pub(super) fn connect_extras(&self, cx: &mut Context<Self>) -> Div {
        let auto = self.auto_connect();
        let remembered = self.remembered_ids();
        let remembered_free = !remembered.is_empty() && !remembered.iter().any(|i| self.row_busy(i));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(Space::MD)
            .child(
                kit::button("dev-discover", Some(Icon::Search), t(cx, "devices.conn.discover"), ButtonKind::Secondary, !self.discovering(), cx)
                    .debug_selector(|| "dev.discover".into())
                    .on_click(cx.listener(|this, _, _, cx| this.discover(cx))),
            )
            .child(
                kit::button("dev-remembered", Some(Icon::Refresh), t(cx, "devices.conn.remembered"), ButtonKind::Secondary, remembered_free, cx)
                    .debug_selector(|| "dev.remembered".into())
                    .on_click(cx.listener(|this, _, _, cx| this.connect_remembered(cx))),
            )
            .child(div().flex_1())
            .child(kit::caption(t(cx, "devices.conn.autoConnect"), cx))
            .child(
                kit::switch_compact("dev-auto-connect", auto, self.snap.ready().is_some(), cx)
                    .debug_selector(|| "dev.autoConnect".into())
                    .on_click(cx.listener(move |this, _, _, cx| this.set_auto_connect(!auto, cx))),
            )
    }

    pub(super) fn rename_box(&self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(Space::XXS)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| match ev.keystroke.key.as_str() {
                "enter" => {
                    cx.stop_propagation();
                    this.commit_rename(cx);
                }
                "escape" => {
                    cx.stop_propagation();
                    this.cancel_rename(cx);
                }
                _ => {}
            }))
            .child(kit::field_box(cx).child(div().flex_1().child(self.rename.clone())))
            .child(kit::caption(t(cx, "devices.conn.renameHint"), cx))
            .into_any_element()
    }

    pub(super) fn row_buttons(&self, i: usize, a: &AdbDevice, name: &str, cx: &mut Context<Self>) -> Div {
        let busy = self.row_busy(&a.id);
        let id = a.id.clone();
        let mut row = div().flex().flex_none().items_center().gap(Space::XXS).child(
            kit::icon_button(("dev-rename", i), Icon::Edit, cx)
                .debug_selector({
                    let id = a.id.clone();
                    move || format!("devices.rename.{id}")
                })
                .tooltip(kit::tip(t_args(cx, "devices.conn.rename", &[("name", name.to_owned())])))
                .when(!busy && self.renaming().is_none(), |b| b.on_click(cx.listener(move |this, _, window, cx| this.begin_rename(&id, Some(window), cx)))),
        );
        for (j, action) in row_actions(a).into_iter().enumerate() {
            let id = a.id.clone();
            let label: SharedString = t(cx, action.key());
            row = row.child(
                kit::icon_button(("dev-act", i * 8 + j), action_icon(action), cx)
                    .debug_selector(move || format!("devices.act.{action:?}"))
                    .tooltip(kit::tip(label))
                    .when(busy, |b| b.opacity(0.5))
                    .when(!busy, |b| b.on_click(cx.listener(move |this, _, _, cx| this.row_action(action, &id, cx)))),
            );
        }
        row
    }
}
