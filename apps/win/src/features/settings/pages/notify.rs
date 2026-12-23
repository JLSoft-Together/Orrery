use super::super::data::card_of;
use super::super::view::SettingsView;
use super::rows::{field_id, minutes_label, named_id};
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, e2e_id, mark};
use crate::ui::tokens::{Size, Space};
use crate::vm::notify::{NotifySink, test_note};
use crate::vm::prefs_store;
use crate::vm::status::Status;
use gpui::{Context, Div, SharedString, div, prelude::*};

pub const KINDS: [(&str, &str, Option<&str>); 10] = [
    ("waiting", "toastWaiting", Some("notifyWaiting")),
    ("done", "toastDone", Some("notifyDone")),
    ("stuck", "toastStuck", Some("notifyStuck")),
    ("loop", "toastLoop", Some("notifyLoop")),
    ("context", "toastContext", Some("notifyContext")),
    ("limit", "toastLimit", Some("notifyLimit")),
    ("job", "toastJob", None),
    ("idle", "toastIdle", None),
    ("sensitive", "toastSensitive", None),
    ("disk", "toastDisk", None),
];

impl SettingsView {
    pub fn send_test_toast(&mut self, cx: &mut Context<Self>) {
        let Some(sink) = cx.try_global::<NotifySink>().map(|s| s.0.clone()) else { return };
        let (title, body, open) = (t(cx, "settings.toastTest.title"), t(cx, "settings.toastTest.body"), t(cx, "settings.toastTest.open"));
        sink.post(&test_note(title.to_string(), body.to_string(), open.to_string()));
        self.error = None;
        self.note = Some("settings.toastTest.ok");
        cx.notify();
    }

    fn kind_cell(&self, id: &'static str, enabled: bool, cx: &mut Context<Self>) -> Div {
        let on = prefs_store::get(cx).flag(id);
        let cb = kit::checkbox(field_id(id), on, enabled, cx).on_click(move |_, _, cx| {
            if enabled {
                prefs_store::update(cx, |p| p.set_flag(id, !on));
                cx.refresh_windows();
            }
        });
        div().w(Size::COL_SM).flex().justify_center().child(cb)
    }

    fn events_table(&self, cx: &mut Context<Self>) -> Div {
        let p = prefs_store::get(cx).clone();
        let head = div()
            .flex()
            .items_center()
            .gap(Space::MD)
            .child(kit::caption(t(cx, "settingsV79.colEvent"), cx).flex_1())
            .child(kit::caption(t(cx, "settingsV79.colToast"), cx).w(Size::COL_SM).text_center())
            .child(kit::caption(t(cx, "settingsV79.colApp"), cx).w(Size::COL_SM).text_center());
        let mut table = div().flex().flex_col().gap(Space::XS).child(head).children(mark(e2e_id("table", "settings-notify"), "table"));
        for (kind, toast_id, app_id) in KINDS {
            let os = self.kind_cell(toast_id, p.flag("toast"), cx);
            let app = match app_id {
                Some(id) => self.kind_cell(id, p.flag("notifyEnable"), cx),
                None => div().w(Size::COL_SM).flex().justify_center().child(kit::caption(SharedString::from("-"), cx)),
            };
            let text = div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(kit::body(t(cx, &format!("settingsV79.events.{kind}")), cx))
                .child(kit::caption(t(cx, &format!("settings.toastKind.{kind}")), cx));
            let row = div().flex().items_center().gap(Space::MD).min_h(Size::OPTION_COMPACT).child(text).child(os).child(app);
            table = table.child(self.flash_row(event_id(kind), row, cx));
        }
        table
    }

    pub(in crate::features::settings) fn notify_groups(&self, cx: &mut Context<Self>) -> Vec<(SharedString, Vec<Div>)> {
        let p = prefs_store::get(cx).clone();
        let mut channels = Vec::new();
        if self.env.toast {
            channels.push(self.flag_row("toast", true, cx));
            let test = kit::button(named_id("testToast"), Some(Icon::Send), t(cx, "settings.toastTest.action"), ButtonKind::Secondary, p.flag("toast") && self.busy.is_none(), cx)
                .on_click(cx.listener(|this, _, _, cx| this.send_test_toast(cx)));
            channels.push(self.labeled("testToast", test, cx));
            if p.flag("toast") && !p.flag("notifyEnable") {
                channels.push(
                    kit::banner(Icon::Error, Status::Error, cx)
                        .child(t(cx, "settings.toastHealth.appOff"))
                        .children(mark(e2e_id("banner", "settings-notify-health"), "alert")),
                );
            }
        }
        channels.push(self.flag_row("notifyEnable", true, cx));
        let mut events = vec![self.events_table(cx)];
        if self.env.terminals {
            events.push(self.flag_row("clash", true, cx));
        }
        vec![(t(cx, "settingsV79.channels"), channels), (t(cx, "settingsV79.eventsTitle"), events)]
    }

    pub(in crate::features::settings) fn notify_quiet_rows(&self, cx: &mut Context<Self>) -> Vec<Div> {
        if !self.env.notify_data {
            return Vec::new();
        }
        let on = prefs_store::get(cx).flag("quiet");
        vec![self.flag_row("quiet", true, cx), self.time_row("quietFrom", on, cx), self.time_row("quietTo", on, cx), self.count_row("idle", &minutes_label, cx)]
    }

    pub(in crate::features::settings) fn group_card(&self, title: SharedString, rows: Vec<Div>, cx: &mut Context<Self>) -> Div {
        crate::features::settings::look::field(title, card_of(rows, cx), cx)
    }
}

fn event_id(kind: &str) -> &'static str {
    match kind {
        "waiting" => "event-waiting",
        "done" => "event-done",
        "stuck" => "event-stuck",
        "loop" => "event-loop",
        "context" => "event-context",
        "limit" => "event-limit",
        "job" => "event-job",
        "idle" => "event-idle",
        "sensitive" => "event-sensitive",
        _ => "event-disk",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_match_core_vm_notify_rows() {
        for (row, (kind, _, app)) in core_vm::settings::NOTIFY_ROWS.iter().zip(KINDS) {
            assert_eq!(row.kind, kind);
            assert_eq!(row.in_app.is_some(), app.is_some());
        }
    }

    #[test]
    fn kind_ids_exist_in_pref_defs() {
        for (_, toast, app) in KINDS {
            assert!(crate::vm::pref_defs::def(toast).is_some());
            if let Some(a) = app {
                assert!(crate::vm::pref_defs::def(a).is_some());
            }
            assert_eq!(app, core_vm::settings::NOTIFY_ROWS.iter().find(|r| toast.to_lowercase().ends_with(r.kind)).and_then(|r| r.in_app));
        }
    }
}
