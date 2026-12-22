use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Dismiss, Tone};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::{self, Load, num_of};
use crate::vm::model::VmModel;
use crate::vm::status::Status;
use crate::vm::tree::{project_name, session_status, session_title};
use gpui::{App, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*};
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    pub cpu: Option<f64>,
    pub ram: Option<f64>,
    pub used: Option<f64>,
    pub total: Option<f64>,
    pub threads: Option<f64>,
}

pub fn parse_sample(v: &Value) -> Sample {
    Sample { cpu: num_of(v, "cpu"), ram: num_of(v, "ram"), used: num_of(v, "usedBytes"), total: num_of(v, "totalBytes"), threads: num_of(v, "threads") }
}

pub fn bytes(n: f64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n.max(0.0);
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{v:.0} {}", UNITS[i]) } else { format!("{v:.1} {}", UNITS[i]) }
}

pub struct ResourcesView {
    vm: Entity<VmModel>,
    focus: FocusHandle,
    sample: Load<Sample>,
}

impl EventEmitter<Dismiss> for ResourcesView {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourcesEvent {
    Processes,
}

impl EventEmitter<ResourcesEvent> for ResourcesView {}

impl Focusable for ResourcesView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl ResourcesView {
    pub fn new(vm: Entity<VmModel>, cx: &mut Context<Self>) -> ResourcesView {
        let mut v = ResourcesView { vm, focus: cx.focus_handle(), sample: Load::Idle };
        v.refresh(cx);
        v
    }

    pub fn sample(&self) -> &Load<Sample> {
        &self.sample
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.sample = Load::Loading;
        channels::request(cx, "ccm:sys-sample", Vec::new(), |this, r, cx| {
            this.sample = Load::from_reply(r, parse_sample);
            cx.notify();
        });
        cx.notify();
    }

    fn stats(&self, cx: &App) -> gpui::Div {
        let row = div().flex().flex_wrap().gap(Space::MD);
        match &self.sample {
            Load::Ready(s) => {
                let pct = |v: Option<f64>| v.map_or_else(|| t(cx, "res.na").to_string(), |p| format!("{p:.1}%"));
                let mem = match (s.used, s.total) {
                    (Some(u), Some(tt)) => format!("{} / {}", bytes(u), bytes(tt)),
                    _ => t(cx, "res.na").to_string(),
                };
                let app = self.vm.read(cx).state.ram_bytes.map_or_else(|| t(cx, "res.na").to_string(), bytes);
                row.child(kit::stat(t(cx, "res.cpu"), pct(s.cpu), cx))
                    .child(kit::stat(t(cx, "res.ram"), pct(s.ram), cx))
                    .child(kit::stat(t(cx, "res.memory"), mem, cx))
                    .child(kit::stat(t(cx, "res.app"), app, cx))
                    .child(kit::stat(t(cx, "res.threads"), s.threads.map_or_else(|| t(cx, "res.na").to_string(), |n| format!("{n:.0}")), cx))
            }
            Load::Failed(e) => row.child(kit::notice(t_args(cx, e.key(), &[("detail", e.detail())]), cx)),
            _ => row.child(kit::shimmer(2, cx).w_full()),
        }
    }

    fn sessions(&self, cx: &App) -> gpui::Div {
        let vm = self.vm.read(cx);
        let head = kit::table_head(cx)
            .child(kit::cell(Size::COL_LG).child(t(cx, "res.col.session")))
            .child(kit::cell(Size::COL_MD).child(t(cx, "res.col.project")))
            .child(kit::cell(Size::COL_MD).child(t(cx, "res.col.status")))
            .child(kit::cell(Size::COL_SM).child(t(cx, "res.col.pid")));
        let mut list = div().flex().flex_col().child(head);
        let live: Vec<_> = vm.state.terminals.iter().filter(|tm| tm.ended_at.is_none()).collect();
        for (i, tm) in live.iter().enumerate() {
            let st = session_status(tm);
            let pid = tm.process_id.map_or_else(|| "-".to_owned(), |p| p.to_string());
            list = list.child(
                kit::table_row(("res-row", i), false, cx)
                    .child(kit::cell(Size::COL_LG).child(SharedString::from(crate::vm::share::name(cx, &session_title(tm)))))
                    .child(kit::cell(Size::COL_MD).child(SharedString::from(crate::vm::share::name(cx, &tm.cwd.as_deref().map(project_name).unwrap_or_default()))))
                    .child(kit::cell(Size::COL_MD).child(kit::status_label(st, t(cx, st.key()), cx)))
                    .child(kit::cell(Size::COL_SM).child(kit::mono(SharedString::from(pid), Tone::Secondary, cx))),
            );
        }
        if live.is_empty() {
            list = list.child(kit::caption(t(cx, "res.noSessions"), cx).p(Space::MD));
        }
        list
    }

    fn conflicts(&self, cx: &App) -> Option<gpui::Div> {
        let vm = self.vm.read(cx);
        if vm.state.conflicts.is_empty() {
            return None;
        }
        let mut col = kit::section(t(cx, "res.ports"), cx);
        for c in &vm.state.conflicts {
            let who = c.holder.as_ref().map(|h| format!("{} ({})", h.name, h.pid)).unwrap_or_default();
            col = col.child(
                kit::banner(Icon::Error, Status::Error, cx).child(SharedString::from(t_args(cx, "res.portBusy", &[("port", c.port.to_string()), ("who", who)]).to_string())),
            );
        }
        Some(col)
    }
}

impl Render for ResourcesView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let foot = kit::modal_foot(cx)
            .child(
                kit::button("res-procs", Some(Icon::List), t(cx, "res.procs.open"), ButtonKind::Ghost, true, cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(ResourcesEvent::Processes))),
            )
            .child(
                kit::button("res-refresh", Some(Icon::Refresh), t(cx, "res.refresh"), ButtonKind::Secondary, !self.sample.is_loading(), cx)
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
            )
            .child(kit::button("res-close", None, t(cx, "res.close"), ButtonKind::Primary, true, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(Dismiss))));
        kit::modal(cx)
            .id("resources")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.emit(Dismiss);
                }
            }))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(Size::MODAL_W)
            .max_h(Size::MODAL_H)
            .child(kit::modal_head(Icon::Mem, t(cx, "res.title"), cx))
            .child(
                div()
                    .id("res-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(Space::X3L)
                    .flex()
                    .flex_col()
                    .gap(Space::XXL)
                    .child(self.stats(cx))
                    .children(self.conflicts(cx))
                    .child(kit::section(t(cx, "res.sessions"), cx).child(self.sessions(cx))),
            )
            .child(foot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_sample_and_formats_bytes() {
        let s = parse_sample(&json!({ "cpu": 12.5, "ram": null, "totalBytes": 2048, "usedBytes": 1024, "threads": 9 }));
        assert_eq!((s.cpu, s.ram, s.total, s.threads), (Some(12.5), None, Some(2048.0), Some(9.0)));
        assert_eq!(bytes(512.0), "512 B");
        assert_eq!(bytes(1536.0), "1.5 KB");
        assert_eq!(bytes(34359738368.0), "32.0 GB");
    }
}
