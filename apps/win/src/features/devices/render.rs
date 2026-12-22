use super::install::Target;
use super::view::{DeviceTool, DevicesEvent, DevicesView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::Load;
use crate::vm::devices::AvdMode;
use crate::vm::devices_merge::{DeviceRow, RowKind};
use crate::vm::status::Status;
use gpui::{AnyElement, Context, Div, IntoElement, Render, SharedString, Window, div, prelude::*};

impl DevicesView {
    fn row(&self, i: usize, r: &DeviceRow, cx: &mut Context<Self>) -> AnyElement {
        let key = r.key.clone();
        let sel = self.selection.contains(&r.key);
        let online = r.is_online();
        let st = if online { Status::Working } else { Status::Idle };
        let sub = match (&r.adb, &r.avd) {
            (Some(a), _) => format!("{} {}", a.transport, a.id),
            (None, Some(v)) => v.api.map_or_else(String::new, |api| format!("API {api}")),
            _ => String::new(),
        };
        let renaming = r.adb.as_ref().is_some_and(|a| self.renaming() == Some(a.id.as_str()));
        let title = if renaming {
            self.rename_box(cx)
        } else {
            div().flex().child(kit::truncate(SharedString::from(r.name.clone()))).into_any_element()
        };
        let mut row = kit::table_row(("dev-row", i), sel, cx)
            .child(kit::checkbox(("dev-check", i), sel, true, cx).on_click(cx.listener(move |this, _, _, cx| this.toggle(&key, cx))))
            .child(kit::icon(if r.kind == RowKind::Emulator { Icon::Desktop } else { Icon::Device }, Tone::Secondary, cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(title)
                    .child(kit::caption(SharedString::from(format!("{} {sub}", r.model)), cx)),
            )
            .child(kit::status_label(st, t(cx, if online { "devices.online" } else { "devices.offline" }), cx));
        if let (true, Some(a)) = (online, &r.adb) {
            if a.screen_off {
                let serial = a.id.clone();
                row = row.child(
                    kit::button(("dev-screen-on", i), Some(Icon::Device), t(cx, "devices.screenOn"), ButtonKind::Secondary, self.busy.is_none(), cx)
                        .debug_selector(|| "devices.screenOn".into())
                        .on_click(cx.listener(move |this, _, _, cx| this.screen_on(&serial, cx))),
                );
            }
            for (j, tool) in DeviceTool::ROW.into_iter().enumerate() {
                let (serial, name) = (a.id.clone(), r.name.clone());
                row = row.child(
                    kit::icon_button(("dev-tool", i * 8 + j), tool.icon(), cx)
                        .tooltip(kit::tip(t(cx, tool.key())))
                        .on_click(cx.listener(move |_, _, _, cx| cx.emit(DevicesEvent::Open(tool, serial.clone(), name.clone())))),
                );
            }
            let target = Target { serial: a.id.clone(), name: r.name.clone() };
            row = row.child(
                kit::icon_button(("dev-install", i), Icon::Download, cx)
                    .tooltip(kit::tip(t(cx, "devices.install.button")))
                    .on_click(cx.listener(move |this, _, _, cx| this.start_install(vec![target.clone()], cx))),
            );
        }
        if let Some(a) = &r.adb {
            row = row.child(self.row_buttons(i, a, &r.name, cx));
        }
        if let Some(avd) = &r.avd {
            let busy = self.busy.is_some();
            let (n1, n2, n3, n4) = (avd.name.clone(), avd.name.clone(), avd.name.clone(), avd.name.clone());
            row = if online {
                row.child(
                    kit::button(("dev-avd-stop", i), Some(Icon::Stop), t(cx, "devices.stop"), ButtonKind::Secondary, !busy, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.stop_avd(&n1, cx))),
                )
            } else {
                row.child(
                    kit::button(("dev-avd-start", i), Some(Icon::Play), t(cx, "devices.start"), ButtonKind::Secondary, !busy, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.start_avd(&n2, AvdMode::Normal, cx))),
                )
                .child(
                    kit::button(("dev-avd-cold", i), None, t(cx, "devices.cold"), ButtonKind::Ghost, !busy, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.start_avd(&n3, AvdMode::Cold, cx))),
                )
                .child(
                    kit::button(("dev-avd-wipe", i), None, t(cx, "devices.wipe"), ButtonKind::Ghost, !busy, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.start_avd(&n4, AvdMode::Wipe, cx))),
                )
            };
        }
        row.into_any_element()
    }

    fn connect_bar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(div().flex_1().child(kit::field_box(cx).child(div().flex_1().child(self.address.clone()))))
            .child(div().w(Size::COL_MD).child(kit::field_box(cx).child(div().flex_1().child(self.code.clone()))))
            .child(
                kit::button("dev-pair", Some(Icon::Link), t(cx, "devices.connect"), ButtonKind::Primary, self.busy.is_none(), cx)
                    .on_click(cx.listener(|this, _, _, cx| this.pair(cx))),
            )
            .child(
                kit::button("dev-qr", None, t(cx, "devices.qr.button"), ButtonKind::Secondary, true, cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(DevicesEvent::Open(DeviceTool::Qr, String::new(), String::new())))),
            )
    }

    fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Load::Failed(e) = &self.snap {
            return kit::banner(Icon::Error, Status::Error, cx).child(t_args(cx, e.key(), &[("detail", e.detail())])).into_any_element();
        }
        if self.snap.is_loading() {
            return kit::shimmer(4, cx).into_any_element();
        }
        let rows = self.rows();
        if rows.is_empty() {
            let no_adb = self.snap.ready().is_some_and(|s| s.adb.is_none());
            let (title, body) = if no_adb { ("devices.noAdbTitle", "devices.noAdbBody") } else { ("devices.emptyTitle", "devices.emptyBody") };
            return kit::empty_state(Icon::Device, t(cx, title), t(cx, body), cx).h(Size::MODAL_SM).into_any_element();
        }
        let all = self.selection.all_selected(rows.len());
        let mut col = div().flex().flex_col().child(
            kit::table_head(cx).child(kit::checkbox("dev-all", all, true, cx).on_click(cx.listener(|this, _, _, cx| this.select_all(cx)))).child(t_args(
                cx,
                "devices.count",
                &[("count", rows.len().to_string()), ("selected", self.selection.0.len().to_string())],
            )),
        );
        for (i, r) in rows.iter().enumerate() {
            col = col.child(self.row(i, r, cx));
        }
        col.into_any_element()
    }
}

impl Render for DevicesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let avd_err = self.avds.ready().and_then(|r| r.as_ref().err()).cloned();
        let adb = self.snap.ready().and_then(|s| s.adb.clone());
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::caption(SharedString::from(adb.map_or_else(|| t(cx, "set.devices.noAdb").to_string(), |a| format!("adb {a}"))), cx).flex_1())
            .child(kit::button("dev-add", Some(Icon::Plus), t(cx, "devices.add"), ButtonKind::Secondary, true, cx).on_click(cx.listener(|this, _, _, cx| {
                this.connect_open = !this.connect_open;
                cx.notify();
            })))
            .child(
                kit::button("dev-install-sel", Some(Icon::Download), t_args(cx, "devices.install.selected", &[("count", self.selected_targets().len().to_string())]), ButtonKind::Secondary, self.install.is_none() && !self.selected_targets().is_empty(), cx)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let targets = this.selected_targets();
                        this.start_install(targets, cx);
                    })),
            )
            .child(kit::button("dev-reload", Some(Icon::Refresh), t(cx, "devices.reload"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.reload(cx))));
        let mut body = div().flex().flex_col().gap(Space::XL).child(head);
        if self.connect_open {
            body = body.child(self.connect_bar(cx)).child(self.connect_extras(cx));
        }
        if let Some(card) = self.install_card(cx) {
            body = body.child(card);
        }
        if let Some(b) = &self.busy {
            body = body.child(kit::banner(Icon::Working, Status::Working, cx).child(t_args(cx, "devices.busy", &[("what", b.clone())])));
        } else if let Some(n) = self.busy_note(cx) {
            body = body.child(kit::banner(Icon::Working, Status::Working, cx).child(n));
        } else if let Some(n) = &self.note {
            body = body.child(kit::notice(SharedString::from(n.clone()), cx));
        }
        if let Some(e) = avd_err {
            body = body.child(kit::notice(t_args(cx, "devices.avdError", &[("error", e)]), cx));
        }
        if self.avds.ready().is_some_and(|r| r.as_ref().is_ok_and(Vec::is_empty)) {
            body = body.child(kit::caption(t(cx, "devices.noAvd"), cx));
        }
        body = body.child(kit::card(None, cx).p(Space::XS).child(self.list(cx))).child(kit::caption(t(cx, "devices.gaps"), cx));
        kit::canvas_fill(cx)
            .debug_selector(|| "page.devices".into())
            .flex()
            .flex_col()
            .child(kit::page_header(Icon::Device, t(cx, "devices.title"), cx).debug_selector(|| "page.devices.head".into()))
            .child(div().id("devices-body").flex_1().min_h_0().overflow_y_scroll().p(Space::X3L).child(body))
    }
}
