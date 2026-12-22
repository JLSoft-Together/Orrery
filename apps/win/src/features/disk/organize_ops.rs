use super::common::Note;
use super::organize::{OrganizeView, Tab};
use crate::ui::i18n::{t, t_args};
use crate::vm::channels::{self, Load, bool_of, list_of, num_of, str_of};
use crate::vm::disk_dto as dd;
use crate::vm::disk_fmt::format_size;
use crate::vm::disk_organize::{self as org, Junk, Ticket};
use gpui::{Context, PromptLevel, SharedString, Window};
use serde_json::{Value, json};
use std::collections::BTreeSet;

impl OrganizeView {
    pub fn preview(&mut self, cx: &mut Context<Self>) {
        let Some(source) = self.state().map(|s| s.source.clone()).filter(|s| !s.is_empty()) else { return };
        if self.busy {
            return;
        }
        self.drop_plan();
        self.tab = Tab::Plan;
        self.note = None;
        self.plan = Load::Loading;
        let turn = self.plan_gen;
        channels::request(cx, "ccm:organize-plan", vec![json!({ "source": source })], move |this, r, cx| {
            if this.plan_gen == turn {
                this.plan = Load::from_reply(r, org::parse_plan);
                cx.notify();
            }
        });
        cx.notify();
    }

    pub fn toggle_item(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(id) = self.plan().and_then(|p| p.items.get(ix)).map(|i| i.id.clone()) else { return };
        self.plan_active = Some(ix);
        if !self.busy && !self.excluded.remove(&id) {
            self.excluded.insert(id);
        }
        cx.notify();
    }

    fn ask(&mut self, title: SharedString, body: SharedString, ok: SharedString, ticket: Ticket, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy || self.asking {
            return;
        }
        self.asking = true;
        let cancel = t(cx, "set.cancel");
        let answer = window.prompt(PromptLevel::Warning, &title, Some(&body), &[ok.as_ref(), cancel.as_ref()], cx);
        cx.spawn(async move |this, cx| {
            let yes = answer.await == Ok(0);
            let _ = this.update(cx, |v, cx| {
                v.asking = false;
                if yes {
                    v.confirmed(ticket, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn ask_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(plan) = self.plan() else { return };
        let (count, bytes) = plan.kept(&self.excluded);
        if count == 0 {
            return;
        }
        let ticket = Ticket::Run { plan: plan.id.clone(), excluded: self.excluded.clone() };
        let body = t_args(cx, "disk.organize.runBody", &[("count", count.to_string()), ("size", format_size(Some(bytes))), ("source", plan.source.clone())]);
        self.ask(t(cx, "disk.organize.confirmTitle"), body, t(cx, "disk.organize.confirmOk"), ticket, window, cx);
    }

    pub fn ask_undo(&mut self, run: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(r) = self.state().and_then(|s| s.runs.iter().find(|r| r.id == run && !r.undone)) else { return };
        let body = t_args(cx, "disk.organize.undoRunBody", &[("count", format!("{:.0}", r.moved)), ("size", format_size(Some(r.bytes))), ("source", r.source.clone())]);
        self.ask(t(cx, "disk.organize.undoTitle"), body, t(cx, "disk.organize.undo"), Ticket::Undo { run: run.to_owned() }, window, cx);
    }

    pub fn toggle_auto(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.state() else { return };
        if s.auto {
            self.patch(json!({ "auto": false }), cx);
            return;
        }
        let ticket = Ticket::auto(s);
        let folders = s.sources.iter().map(|x| x.path.as_str()).collect::<Vec<_>>().join("\n");
        let body = t_args(cx, "disk.organize.autoFolders", &[("folders", folders)]);
        self.ask(t(cx, "disk.organize.autoTitle"), body, t(cx, "disk.organize.autoOn"), ticket, window, cx);
    }

    fn confirmed(&mut self, ticket: Ticket, cx: &mut Context<Self>) {
        if self.busy || !ticket.holds(self.state(), self.plan(), &self.excluded) {
            self.note = Some(Note::bad(t(cx, "disk.organize.stale")));
            return;
        }
        match ticket {
            Ticket::Run { plan, excluded } => {
                self.send("ccm:organize-run", json!({ "plan": plan, "exclude": excluded }), |this, v, cx| this.ran(&v, cx), cx);
            }
            Ticket::Undo { run } => self.send("ccm:organize-undo", json!({ "run": run }), |this, v, cx| this.undid(&v, cx), cx),
            Ticket::Auto { .. } => self.patch(json!({ "auto": true }), cx),
        }
    }

    fn ran(&mut self, v: &Value, cx: &mut Context<Self>) {
        self.drop_plan();
        if let Some(code) = str_of(v, "error") {
            self.note = Some(Note::bad(t(cx, org::error_key(code))));
            return;
        }
        let failed = list_of(v, "failed").len();
        let text = t_args(cx, "disk.organize.ran", &[("count", format!("{:.0}", num_of(v, "moved").unwrap_or(0.0))), ("size", format_size(num_of(v, "bytes"))), ("failed", failed.to_string())]);
        self.note = Some(Note { text, error: failed > 0 });
        self.tab = Tab::Runs;
        self.load(cx);
    }

    fn undid(&mut self, v: &Value, cx: &mut Context<Self>) {
        if let Some(code) = str_of(v, "error") {
            self.note = Some(Note::bad(t(cx, org::error_key(code))));
        } else {
            let conflicts = list_of(v, "conflicts").len();
            let text = t_args(cx, "disk.organize.undid", &[("count", format!("{:.0}", num_of(v, "restored").unwrap_or(0.0))), ("conflicts", conflicts.to_string())]);
            self.note = Some(Note { text, error: conflicts > 0 });
        }
        self.load(cx);
    }

    pub fn scan_junk(&mut self, cx: &mut Context<Self>) {
        if self.busy || self.junk.is_loading() {
            return;
        }
        self.junk_gen += 1;
        let turn = self.junk_gen;
        self.junk = Load::Loading;
        self.junk_active = None;
        self.picked.clear();
        self.note = None;
        channels::request(cx, "ccm:organize-junk", Vec::new(), move |this, r, cx| {
            if this.junk_gen == turn {
                this.junk = Load::from_reply(r, org::parse_junk);
                this.picked = this.junk().map(Junk::preselect).unwrap_or_default();
                cx.notify();
            }
        });
        cx.notify();
    }

    pub fn toggle_junk(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(path) = self.junk().and_then(|j| j.items.get(ix)).map(|i| i.path.clone()) else { return };
        self.junk_active = Some(ix);
        if !self.busy && !self.picked.remove(&path) {
            self.picked.insert(path);
        }
        cx.notify();
    }

    pub fn remove_junk(&mut self, cx: &mut Context<Self>) {
        let Some(junk) = self.junk() else { return };
        let paths: Vec<String> = junk.items.iter().filter(|i| self.picked.contains(&i.path)).map(|i| i.path.clone()).collect();
        if paths.is_empty() {
            return;
        }
        let arg = dd::delete_args(&paths, false)[0].clone();
        self.send("ccm:diskmap-delete", arg, |this, v, cx| this.junk_removed(&v, cx), cx);
    }

    fn junk_removed(&mut self, v: &Value, cx: &mut Context<Self>) {
        if bool_of(v, "cancelled") {
            return;
        }
        let res = dd::parse_delete(v);
        let gone: BTreeSet<String> = res.done.iter().map(|d| d.path.clone()).collect();
        if let Load::Ready(j) = &mut self.junk {
            j.items.retain(|i| !gone.contains(&i.path));
        }
        self.picked.retain(|p| !gone.contains(p));
        self.junk_active = None;
        let text = t_args(cx, "disk.organize.junk.removed", &[("count", gone.len().to_string()), ("failed", res.failed.len().to_string())]);
        self.note = Some(Note { text, error: !res.failed.is_empty() });
    }
}
