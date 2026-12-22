use super::head::fold_pill;
use super::layout::TabId;
use super::view::WorkspaceView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use crate::vm::agent_jobs::{JOBS_SHOWN, JobRow, PaneJobs, job_key, job_status, pane_jobs};
use crate::vm::tree::age_label;
use core_vm::derive::recap::JobState;
use gpui::{AnyElement, App, Context, IntoElement, MouseButton, MouseDownEvent, Pixels, Point, PromptLevel, SharedString, Window, div, prelude::*};

impl WorkspaceView {
    pub fn pane_jobs(&self, sid: &str, cx: &App) -> PaneJobs {
        let vm = self.vm.read(cx);
        let Some(term) = vm.state.terminal(sid).filter(|t| t.ended_at.is_none() && t.provider.as_deref().is_none_or(|p| p == "claude")) else { return PaneJobs::default() };
        pane_jobs(&vm.state.jobs, term.claude_session_id.as_deref(), jiff::Timestamp::now().as_millisecond())
    }

    pub fn jobs_open(&self) -> Option<&str> {
        self.jobs_pop.as_ref().map(|(s, _)| s.as_str())
    }

    pub fn toggle_jobs(&mut self, sid: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.jobs_pop = if self.jobs_open() == Some(sid) { None } else { Some((sid.to_owned(), at)) };
        cx.notify();
    }

    pub(super) fn jobs_pill(&self, id: TabId, sid: &str, label: SharedString, bare: bool, cx: &mut Context<Self>) -> AnyElement {
        let sid = sid.to_owned();
        div()
            .id(("pane-jobs", id.0))
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.toggle_jobs(&sid, ev.position, cx);
                }),
            )
            .child(fold_pill(("pane-jobs-pill", id.0), Icon::Queue, label, theme(cx).ink_muted, bare, cx))
            .into_any_element()
    }

    fn ask_stop_job(&mut self, id: String, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let title = t_args(cx, "jobs.stopTitle", &[("name", name)]);
        let (body, ok, cancel) = (t(cx, "jobs.stopBody"), t(cx, "jobs.stop"), t(cx, "set.cancel"));
        let answer = window.prompt(PromptLevel::Warning, &title, Some(&body), &[ok.as_ref(), cancel.as_ref()], cx);
        cx.spawn(async move |this, cx| {
            if answer.await == Ok(0) {
                let _ = this.update(cx, |v, cx| {
                    v.vm.update(cx, |m, _| m.stop_job(&id));
                });
            }
        })
        .detach();
    }

    fn job_line(&self, i: usize, job: &JobRow, cx: &mut Context<Self>) -> gpui::Div {
        let mut facts = Vec::new();
        if job.tasks > 0 {
            facts.push(t_args(cx, "jobs.tasks", &[("count", job.tasks.to_string())]).to_string());
        }
        if job.queued > 0 {
            facts.push(t_args(cx, "jobs.queued", &[("count", job.queued.to_string())]).to_string());
        }
        if let Some(secs) = job.age_secs {
            facts.push(age_label(secs));
        }
        let name = crate::vm::share::name(cx, &job.name);
        let mut head = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(div().flex_1().min_w_0().child(kit::truncate(SharedString::from(name.clone()))));
        if job.state != JobState::Done {
            let id = job.id.clone();
            head = head.child(
                kit::button(("job-stop", i), Some(Icon::Stop), t(cx, "jobs.stop"), ButtonKind::Ghost, true, cx)
                    .on_click(cx.listener(move |this, _, window, cx| this.ask_stop_job(id.clone(), name.clone(), window, cx))),
            );
        }
        let state = kit::status_label(job_status(job.state), t(cx, job_key(job.state)), cx);
        let info = div().flex().flex_wrap().items_center().gap(Space::SM).child(state).child(kit::caption(SharedString::from(facts.join(", ")), cx));
        div().flex().flex_col().gap(Space::XS).px(Space::MD).py(Space::XS).child(head).child(info)
    }

    pub(super) fn jobs_layer(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (sid, at) = self.jobs_pop.clone()?;
        let jobs = self.pane_jobs(&sid, cx);
        if !jobs.show_chip() {
            self.jobs_pop = None;
            return None;
        }
        let mut body = div().flex().flex_col().gap(Space::XS);
        let mut index = 0;
        for (title, rows) in [("jobs.here", &jobs.here), ("jobs.other", &jobs.other)] {
            if rows.is_empty() {
                continue;
            }
            body = body.child(kit::menu_section(t(cx, title), cx));
            for job in rows.iter().take(JOBS_SHOWN) {
                body = body.child(self.job_line(index, job, cx));
                index += 1;
            }
            if rows.len() > JOBS_SHOWN {
                let more = t_args(cx, "jobs.more", &[("count", (rows.len() - JOBS_SHOWN).to_string())]);
                body = body.child(div().px(Space::MD).child(kit::caption(more, cx)));
            }
        }
        body = body.child(div().px(Space::MD).py(Space::XS).child(kit::caption(t(cx, "jobs.note"), cx)));
        let pop = kit::floating(at, Size::PEEK_W, body.occlude(), cx);
        let layer = div().absolute().size_full().on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
            this.jobs_pop = None;
            cx.notify();
        }));
        Some(layer.child(pop).into_any_element())
    }
}
