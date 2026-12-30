use super::root::Root;
use crate::features::agent::{AttachSheet, Checkout, CompactSheet, CtxSourcesSheet, NotesSheet, OverlapSheet, PermSheet, ResumeSheet, SessionToolsSheet, TurnReviewSheet};
use crate::features::workspace::{AgentTool, reset_text};
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{SheetEvent, SheetModel, SheetView};
use crate::vm::machines::{LOCAL_ID, SessionRef};
use crate::vm::pasted::attach_dir;
use crate::vm::prefs_store;
use crate::vm::resume::{self, ResumeEntry};
use crate::vm::tree::{project_name, session_title};
use gpui::{AppContext, Context, Task, Window};
use std::collections::BTreeSet;
use std::time::Duration;

pub const OVERLAP_MAX: usize = 8;

#[derive(Default)]
pub struct AgentState {
    pub resume_task: Option<Task<()>>,
    pub armed: Option<BTreeSet<String>>,
}

impl Root {
    pub fn fill_session(&mut self, sid: &str, text: String, cx: &mut Context<Self>) {
        let target = SessionRef { machine: LOCAL_ID.to_owned(), id: sid.to_owned() };
        let input = self.services.input.clone();
        cx.background_spawn(async move { input.insert(&target, &text) }).detach();
    }

    pub fn open_sheet<M: SheetModel>(&mut self, id: &'static str, model: M, sid: String, window: &mut Window, cx: &mut Context<Self>) -> gpui::Entity<SheetView<M>> {
        let view = cx.new(|cx| SheetView::new(model, cx));
        let sub = cx.subscribe_in(&view, window, move |this, _, ev: &SheetEvent, window, cx| match ev {
            SheetEvent::Fill(text) => this.fill_session(&sid, text.clone(), cx),
            SheetEvent::FillSession(s, text) => this.fill_session(s, text.clone(), cx),
            SheetEvent::Open(path) if path.starts_with("http://") || path.starts_with("https://") => cx.open_url(path),
            SheetEvent::Open(path) => {
                let cwd = this.vm.read(cx).state.terminal(&sid).and_then(|t| t.cwd.clone());
                this.close_overlay(window, cx);
                this.workspace.update(cx, |w, cx| w.open_file_link(path, None, cwd.as_deref(), window, cx));
            }
            SheetEvent::Event("git.push", repo) => this.open_log_push(repo, window, cx),
            SheetEvent::Event(tag, payload) => this.sheet_event(tag, payload, &sid, cx),
        });
        self.keep(sub);
        self.open_dialog(id, view.clone(), window, cx);
        view
    }

    fn sheet_event(&mut self, tag: &str, payload: &str, sid: &str, cx: &mut Context<Self>) {
        let now = jiff::Timestamp::now().as_millisecond();
        match tag {
            "resume.set" => {
                let reset = self.vm.read(cx).state.terminal(sid).and_then(|t| resume::reset_at_of(t.limit_hit.as_ref(), now));
                let Some(entry) = reset.and_then(|r| resume::entry_for(sid, payload, r, now)) else { return };
                let text = entry.text.clone();
                prefs_store::update(cx, |p| {
                    resume::upsert(&mut p.resume, entry);
                    p.resume_text = Some(text);
                });
                self.arm_resume(cx);
            }
            "recap.csv" => {
                let saving = crate::features::history::save_csv(payload, cx);
                cx.spawn(async move |this, cx| {
                    let saved = saving.await;
                    let _ = this.update(cx, |root, cx| {
                        let key = match saved {
                            crate::features::history::Saved::Done => "x2.recap.saved",
                            crate::features::history::Saved::Failed => "x2.recap.saveFailed",
                            crate::features::history::Saved::Cancelled => return,
                        };
                        root.note_toast(crate::ui::i18n::t(cx, key).to_string(), cx);
                    });
                })
                .detach();
            }
            "resume.cancel" => {
                prefs_store::update(cx, |p| resume::without(&mut p.resume, payload));
                self.arm_resume(cx);
            }
            _ => {}
        }
        cx.notify();
    }

    pub fn arm_resume(&mut self, cx: &mut Context<Self>) {
        let list = prefs_store::try_get(cx).map(|p| p.resume.clone()).unwrap_or_default();
        let Some(at) = resume::next_fire(&list) else {
            self.agent.resume_task = None;
            return;
        };
        let wait = resume::delay_to(at, jiff::Timestamp::now().as_millisecond());
        let timer = cx.background_executor().timer(Duration::from_millis(wait.unsigned_abs()));
        self.agent.resume_task = Some(cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |r, cx| r.fire_resume(cx));
        }));
    }

    pub fn fire_resume(&mut self, cx: &mut Context<Self>) {
        let now = jiff::Timestamp::now().as_millisecond();
        let list = prefs_store::try_get(cx).map(|p| p.resume.clone()).unwrap_or_default();
        let (due, rest) = resume::split_due(&list, now);
        prefs_store::update(cx, |p| p.resume = rest);
        let live: BTreeSet<String> = self.vm.read(cx).state.terminals.iter().filter(|t| t.ended_at.is_none()).map(|t| t.id.clone()).collect();
        for ResumeEntry { pane, text, .. } in resume::fill_order(due) {
            if live.contains(&pane) {
                self.fill_session(&pane, text, cx);
            }
        }
        self.arm_resume(cx);
    }

    pub(super) fn check_context(&mut self, active: bool, cx: &mut Context<Self>) {
        let prefs = prefs_store::try_get(cx).cloned().unwrap_or_default();
        if self.agent.armed.is_none() {
            self.agent.armed = Some(prefs.context_warned.iter().cloned().collect());
            self.arm_resume(cx);
        }
        let samples: Vec<(String, Option<u64>)> = {
            let st = &self.vm.read(cx).state;
            st.terminals.iter().filter(|t| t.ended_at.is_none()).map(|t| (t.id.clone(), st.main_agent(&t.id).and_then(|a| a.context_tokens))).collect()
        };
        let armed = self.agent.armed.clone().unwrap_or_default();
        let (fire, next) = crate::vm::ctx_meter::crossings(&armed, &samples, prefs.context_warn);
        if next != armed {
            let keep = crate::vm::ctx_meter::keep_warned(next.clone());
            prefs_store::update(cx, |p| p.context_warned = keep);
            self.agent.armed = Some(next);
        }
        if fire.is_empty() || active || !prefs.notifications || !prefs.flag("notifyContext") {
            return;
        }
        for id in fire {
            let title = crate::vm::share::name(cx, &self.vm.read(cx).state.terminal(&id).map(session_title).unwrap_or_default());
            let n = crate::vm::notify::Notification {
                id: format!("context:{id}"),
                thread: "context".into(),
                title: t(cx, "agent.ctx.warnTitle").to_string(),
                body: t_args(cx, "agent.ctx.warnBody", &[("title", title)]).to_string(),
                session: SessionRef { machine: LOCAL_ID.to_owned(), id },
                security: false,
                open_label: t(cx, "notify.open").to_string(),
                actions: Vec::new(),
                reply: None,
            };
            self.services.notifier.post(&n);
            self.posted.push(n);
        }
    }

    pub fn turn_review_pair(&mut self, r: &SessionRef, root: String, before: String, after: String, window: &mut Window, cx: &mut Context<Self>) {
        if !r.is_local() {
            return;
        }
        self.open_sheet("turn", TurnReviewSheet::for_pair(root, before, after), r.id.clone(), window, cx);
    }

    pub fn agent_tool(&mut self, tool: AgentTool, sid: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(term) = self.vm.read(cx).state.terminal(&sid).cloned() else { return };
        let cwd = term.cwd.clone().unwrap_or_default();
        match tool {
            AgentTool::Queue => self.open_queue(sid, window, cx),
            AgentTool::Resume => {
                let now = jiff::Timestamp::now().as_millisecond();
                let reset_at = resume::reset_at_of(term.limit_hit.as_ref(), now);
                let prefs = prefs_store::try_get(cx).cloned().unwrap_or_default();
                let scheduled = prefs.resume.iter().find(|e| e.pane == sid).map(|e| reset_text(e.at, cx));
                let text = prefs.resume.iter().find(|e| e.pane == sid).map(|e| e.text.clone()).or(prefs.resume_text).unwrap_or_else(|| t(cx, "agent.resume.default").to_string());
                let model = ResumeSheet { session: sid.clone(), reset_at, reset_label: reset_at.map(|a| reset_text(a, cx)).unwrap_or_default(), scheduled, text };
                self.open_sheet("resume", model, sid, window, cx);
            }
            AgentTool::Compact => {
                let busy = term.status == "working";
                self.open_sheet("compact", CompactSheet::new(cwd, busy), sid, window, cx);
            }
            AgentTool::CtxSources => {
                self.open_sheet("ctx", CtxSourcesSheet::new(cwd), sid, window, cx);
            }
            AgentTool::PermAdvisor => {
                self.open_sheet("perm", PermSheet::new(cwd, term.denied_tools.clone()), sid, window, cx);
            }
            AgentTool::Notes => {
                self.open_sheet("notes", NotesSheet::new(cwd), sid, window, cx);
            }
            AgentTool::SessionTools => {
                self.open_sheet("tools", SessionToolsSheet::new(cwd, sid.clone()), sid, window, cx);
            }
            AgentTool::TurnReview => {
                self.open_sheet("turn", TurnReviewSheet::new(cwd), sid, window, cx);
            }
            AgentTool::Overlap => {
                let own = Checkout { session: sid.clone(), label: project_name(&cwd), cwd: cwd.clone() };
                let others: Vec<Checkout> = self
                    .vm
                    .read(cx)
                    .state
                    .terminals
                    .iter()
                    .filter(|o| o.id != sid && o.ended_at.is_none())
                    .filter_map(|o| o.cwd.clone().filter(|c| *c != cwd).map(|c| Checkout { session: o.id.clone(), label: project_name(&c), cwd: c }))
                    .take(OVERLAP_MAX)
                    .collect();
                self.open_sheet("overlap", OverlapSheet::new(own, others), sid, window, cx);
            }
            AgentTool::Attach => {
                let pasted = self.workspace.read(cx).pasted_images(&sid);
                self.open_sheet("attach", AttachSheet::new(attach_dir(), pasted), sid, window, cx);
            }
        }
    }

    pub fn open_queue(&mut self, sid: String, window: &mut Window, cx: &mut Context<Self>) {
        let title = crate::vm::share::name(cx, &self.vm.read(cx).state.terminal(&sid).map(session_title).unwrap_or_default());
        let target = sid.clone();
        let view = cx.new(|cx| crate::features::agent::QueueView::new(sid, title, cx));
        let sub = cx.subscribe(&view, move |this, _, ev: &crate::features::agent::QueueEvent, cx| match ev {
            crate::features::agent::QueueEvent::Fill(text) => this.fill_session(&target, text.clone(), cx),
        });
        self.keep(sub);
        self.open_dialog("queue", view, window, cx);
    }
}
