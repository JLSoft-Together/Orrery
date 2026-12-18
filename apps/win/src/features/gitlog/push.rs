use super::ops::{AccountSave, Op, error_text};
use super::push_model::{PreviewAsk, PushForm};
use super::refs_model::push_ref;
use super::view::LogView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{InputEvent, Select, SelectEvent, SelectModel, SelectOption, TextInput, Timer};
use crate::vm::git_remote::{self, Access, OpError, PushOutcome, PushReq};
use crate::vm::prefs_store;
use gpui::{AppContext, Context, Entity, FocusHandle, Focusable, SharedString, Subscription, Window};
use serde_json::{Map, Value, json};
use std::time::Duration;

const TYPING: Duration = Duration::from_millis(250);
const AUTO: &str = "auto";
const SYSTEM: &str = "system";

pub struct PushStops {
    pub upstream: FocusHandle,
    pub manage: FocusHandle,
    pub cancel: FocusHandle,
    pub push: FocusHandle,
    pub back: FocusHandle,
    pub anyway: FocusHandle,
}

pub struct PushDialog {
    pub form: PushForm,
    pub input: Entity<TextInput>,
    pub remote: Option<Entity<Select>>,
    pub account: Option<Entity<Select>>,
    pub focus: FocusHandle,
    pub stops: PushStops,
    opened: u64,
    typing: Timer,
    subs: Vec<Subscription>,
    remote_sub: Option<Subscription>,
    account_sub: Option<Subscription>,
}

impl LogView {
    pub fn push_form(&self) -> Option<&PushForm> {
        self.ops.push.as_ref().map(|d| &d.form)
    }

    pub fn push_input(&self) -> Option<Entity<TextInput>> {
        self.ops.push.as_ref().map(|d| d.input.clone())
    }

    pub fn open_push(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.allowed().push {
            return;
        }
        self.open_push_for(None, window, cx);
    }

    pub(super) fn open_wanted_push(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.compact.is_some() || !super::wanted::take_push(&self.repo, cx) {
            return;
        }
        let head = self.state.refs.as_ref().and_then(|r| r.head.branch.clone()).filter(|b| !b.is_empty());
        let free = self.state.root.is_some() && self.ops.busy.is_none() && !self.ops.dialog_open();
        match head.filter(|_| free) {
            Some(branch) => self.open_push_for(Some(format!("refs/heads/{branch}")), window, cx),
            None => self.say(t(cx, "log.push.noBranch"), true, cx),
        }
    }

    fn open_push_for(&mut self, forced: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(root), Some(refs)) = (self.state.root.clone(), self.state.refs.as_ref()) else { return };
        let Some(reference) = forced.or_else(|| push_ref(self.picked().as_ref(), refs)) else { return };
        self.ops.remember_focus(window, cx);
        self.ops.notice = None;
        let input = cx.new(|cx| TextInput::new(SharedString::default(), Some(Icon::Branch), cx).named("log-push-branch"));
        let sub = cx.subscribe(&input, |this: &mut LogView, _, ev: &InputEvent, cx| match ev {
            InputEvent::Changed(q) => this.type_push_branch(q, cx),
        });
        let opened = self.ops.next_seq();
        let name = input.read(cx).focus_handle(cx);
        let h = || cx.focus_handle();
        let stops = PushStops { upstream: h(), manage: h(), cancel: h(), push: h(), back: h(), anyway: h() };
        let focus = cx.focus_handle();
        let mut form = PushForm::open(&root, &reference, opened);
        form.saving = self.ops.saving.is_some();
        self.ops.push = Some(PushDialog {
            form,
            input,
            remote: None,
            account: None,
            focus,
            stops,
            opened,
            typing: Timer::default(),
            subs: vec![sub],
            remote_sub: None,
            account_sub: None,
        });
        window.focus(&name, cx);
        self.reload_preview(Access::Ask, cx);
    }

    pub fn close_push(&mut self, cx: &mut Context<Self>) {
        if self.ops.push.as_ref().is_some_and(|d| !d.form.busy) {
            self.drop_push(cx);
        }
    }

    fn drop_push(&mut self, cx: &mut Context<Self>) {
        if let Some(mut d) = self.ops.push.take() {
            d.typing.cancel();
            d.subs.clear();
            self.ops.give_focus_back();
            cx.notify();
        }
    }

    pub(super) fn reload_preview(&mut self, access: Access, cx: &mut Context<Self>) {
        let seq = self.ops.next_seq();
        let Some(d) = self.ops.push.as_mut().filter(|d| !d.form.busy && d.form.blocked.is_none() && d.form.problem().is_none()) else { return };
        let ask = d.form.again(seq);
        self.send_preview(ask, access, cx);
    }

    fn send_preview(&mut self, ask: PreviewAsk, access: Access, cx: &mut Context<Self>) {
        let Some(d) = self.ops.push.as_ref() else { return };
        let mut req = Map::new();
        req.insert("root".into(), json!(d.form.root));
        req.insert("ref".into(), json!(d.form.reference));
        for (k, v) in [("remote", &ask.remote), ("branch", &ask.branch)] {
            if let Some(v) = v {
                req.insert(k.into(), json!(v));
            }
        }
        let cwd = self.repo.clone();
        git_remote::ask(cx, &cwd, git_remote::PUSH_PREVIEW, vec![Value::Object(req)], access, move |v: &mut LogView, reply, cx| {
            let Some(d) = v.ops.push.as_mut() else { return };
            let before = d.form.remote.clone();
            if !d.form.on_preview(&ask, git_remote::preview_result(reply)) {
                return;
            }
            let (input, branch) = (d.input.clone(), d.form.branch.clone());
            if input.read(cx).text() != branch {
                input.update(cx, |i, cx| i.set_text(&branch, cx));
            }
            v.sync_push_input(cx);
            v.sync_remote_select(cx);
            let known = v.push_form().is_some_and(|f| f.gh.repo.is_some() && f.remote == before);
            if !known && v.push_form().is_some_and(|f| f.shown().is_some()) {
                v.load_account(None, cx);
            }
            cx.notify();
        });
        cx.notify();
    }

    fn sync_push_input(&mut self, cx: &mut Context<Self>) {
        let Some(d) = self.ops.push.as_ref() else { return };
        let (bad, off) = (d.form.problem().is_some(), d.form.busy);
        d.input.update(cx, |i, cx| {
            if i.is_invalid() != bad {
                i.set_invalid(bad, cx);
            }
            if i.is_disabled() != off {
                i.set_disabled(off, cx);
            }
        });
    }

    pub fn type_push_branch(&mut self, text: &str, cx: &mut Context<Self>) {
        let seq = self.ops.next_seq();
        let Some(d) = self.ops.push.as_mut().filter(|d| d.form.branch != text && !d.form.busy) else { return };
        if d.form.type_branch(text, seq) {
            d.typing.set(cx, TYPING, |v: &mut LogView, cx| v.reload_preview(Access::Ask, cx));
        } else {
            d.typing.cancel();
        }
        self.sync_push_input(cx);
        cx.notify();
    }

    pub fn pick_push_remote(&mut self, remote: &str, cx: &mut Context<Self>) {
        let seq = self.ops.next_seq();
        let Some(d) = self.ops.push.as_mut().filter(|d| d.form.remote != remote && !d.form.busy) else { return };
        d.typing.cancel();
        d.form.gh = Default::default();
        d.form.gh_seq = seq;
        d.account = None;
        let ask = d.form.pick_remote(remote, seq);
        self.send_preview(ask, Access::Ask, cx);
    }

    fn sync_remote_select(&mut self, cx: &mut Context<Self>) {
        let Some((list, at)) = self.push_form().and_then(|f| f.shown().map(|p| (p.remotes.clone(), f.remote.clone()))) else { return };
        let Some(d) = self.ops.push.as_mut() else { return };
        if list.len() < 2 {
            d.remote = None;
            d.remote_sub = None;
            return;
        }
        let same = d.remote.as_ref().is_some_and(|s| {
            let s = s.read(cx);
            s.value().as_deref() == Some(at.as_str()) && s.model().options.iter().map(|o| o.value.as_ref()).eq(list.iter().map(String::as_str))
        });
        if same {
            return;
        }
        let options = list.iter().map(|r| SelectOption::new(r, r.clone())).collect();
        let model = SelectModel::new(options, list.iter().position(|r| *r == at), false);
        let label = t(cx, "log.push.remote");
        let select = cx.new(|cx| Select::new("log-push-remote", label, model, cx));
        let sub = cx.subscribe(&select, |this: &mut LogView, _, ev: &SelectEvent, cx| {
            let SelectEvent::Changed(r) = ev;
            this.pick_push_remote(r, cx);
        });
        if let Some(d) = self.ops.push.as_mut() {
            d.remote = Some(select);
            d.remote_sub = Some(sub);
        }
    }

    pub fn load_account(&mut self, choice: Option<String>, cx: &mut Context<Self>) {
        let seq = self.ops.next_seq();
        let Some(d) = self.ops.push.as_mut() else { return };
        let (root, remote) = (d.form.root.clone(), d.form.remote.clone());
        if let Some(choice) = choice {
            d.form.failure = None;
            d.form.saving = true;
            cx.notify();
            match self.ops.saving.as_mut() {
                Some(s) => s.next = Some((root, choice)),
                None => self.save_account(root, choice, cx),
            }
            return;
        }
        d.form.gh_seq = seq;
        git_remote::ask_account(cx, &root, &remote, None, move |v: &mut LogView, _, gh, cx| {
            let Some(d) = v.ops.push.as_mut().filter(|d| d.form.gh_seq == seq) else { return };
            d.form.gh = gh;
            v.sync_account_select(cx);
            cx.notify();
        });
    }

    fn save_account(&mut self, root: String, choice: String, cx: &mut Context<Self>) {
        self.ops.saving = Some(AccountSave::default());
        let remote = self.push_form().map(|f| f.remote.clone()).unwrap_or_default();
        git_remote::ask_account(cx, &root, &remote.clone(), Some(choice), move |v: &mut LogView, saved, gh, cx| {
            if let Some((root, choice)) = v.ops.saving.take().and_then(|s| s.next) {
                v.save_account(root, choice, cx);
                return;
            }
            let failed = (!saved).then(|| OpError::new("account"));
            let seq = v.ops.next_seq();
            let Some(d) = v.ops.push.as_mut() else {
                if let Some(e) = failed {
                    v.say(error_text(&e, "", cx), true, cx);
                }
                return;
            };
            d.form.saving = false;
            d.form.failure = failed;
            if d.form.remote == remote {
                d.form.gh_seq = seq;
                d.form.gh = gh;
                v.sync_account_select(cx);
            } else if !d.form.remote.is_empty() {
                v.load_account(None, cx);
            }
            cx.notify();
        });
    }

    fn sync_account_select(&mut self, cx: &mut Context<Self>) {
        let Some(gh) = self.push_form().map(|f| f.gh.clone()) else { return };
        let Some((repo, accounts)) = gh.repo.filter(|_| !gh.accounts.is_empty()).map(|r| (r, gh.accounts)) else {
            if let Some(d) = self.ops.push.as_mut() {
                d.account = None;
                d.account_sub = None;
            }
            return;
        };
        let auto = match repo.account.as_ref().filter(|_| repo.choice == AUTO) {
            Some(a) => t_args(cx, "log.push.accountAutoAs", &[("login", a.label().to_owned())]),
            None => t(cx, "log.push.accountAuto"),
        };
        let mut options = vec![SelectOption::new(AUTO, auto)];
        options.extend(accounts.iter().map(|a| SelectOption::new(&a.id, a.label().to_owned())));
        options.push(SelectOption::new(SYSTEM, t(cx, "log.push.accountSystem")));
        let at = options.iter().position(|o| o.value.as_ref() == repo.choice);
        let label = t(cx, "log.push.account");
        let select = cx.new(|cx| Select::new("log-push-account", label, SelectModel::new(options, at, false), cx));
        let sub = cx.subscribe(&select, |this: &mut LogView, _, ev: &SelectEvent, cx| {
            let SelectEvent::Changed(choice) = ev;
            if this.push_form().is_some_and(|f| !f.busy) {
                this.load_account(Some(choice.to_string()), cx);
            }
        });
        if let Some(d) = self.ops.push.as_mut() {
            d.account = Some(select);
            d.account_sub = Some(sub);
        }
    }

    pub fn toggle_push_upstream(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = self.ops.push.as_mut() {
            d.form.toggle_upstream();
            cx.notify();
        }
    }

    pub fn manage_accounts(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.ops.manage.clone().filter(|_| self.push_form().is_some_and(|f| !f.busy)) else { return };
        self.close_push(cx);
        cx.defer(move |cx| open(cx));
    }

    pub fn submit_push(&mut self, cx: &mut Context<Self>) {
        if self.ops.busy.is_some() {
            return;
        }
        let scan = prefs_store::try_get(cx).is_none_or(|p| p.secret_guard);
        let req = self.ops.push.as_mut().and_then(|d| d.form.submit(scan));
        self.send_push(req, cx);
    }

    pub fn submit_push_anyway(&mut self, cx: &mut Context<Self>) {
        if self.ops.busy.is_none() {
            let req = self.ops.push.as_mut().and_then(|d| d.form.submit_anyway());
            self.send_push(req, cx);
        }
    }

    pub fn back_from_secrets(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = self.ops.push.as_mut() {
            d.form.blocked = None;
            let h = d.stops.push.clone();
            self.ops.send_focus(h);
            self.reload_preview(Access::Quiet, cx);
            cx.notify();
        }
    }

    fn send_push(&mut self, req: Option<PushReq>, cx: &mut Context<Self>) {
        let (Some(req), Some(opened)) = (req, self.ops.push.as_ref().map(|d| d.opened)) else { return };
        self.ops.busy = Some(Op::Push);
        if let Some(h) = self.ops.push.as_ref().map(|d| d.stops.push.clone()) {
            self.ops.send_focus(h);
        }
        self.sync_push_input(cx);
        let name = format!("{}/{}", req.remote, req.branch);
        let cwd = self.repo.clone();
        git_remote::ask(cx, &cwd, git_remote::PUSH, req.args(), Access::Ask, move |v: &mut LogView, reply, cx| {
            v.ops.busy = None;
            let Some(d) = v.ops.push.as_mut().filter(|d| d.opened == opened) else { return };
            let out = git_remote::push_outcome(reply);
            let key = if matches!(out, PushOutcome::NoUpstream(_)) { "log.branches.done.pushedNoUpstream" } else { "log.branches.done.pushed" };
            if d.form.on_push(out) {
                v.drop_push(cx);
                v.report(Ok(()), key, &name, cx);
            } else {
                v.sync_push_input(cx);
                let failed = v.push_form().is_some_and(|f| f.failure.is_some());
                if let Some(h) = v.ops.push.as_ref().filter(|d| d.form.blocked.is_some()).map(|d| d.stops.back.clone()) {
                    v.ops.send_focus(h);
                }
                if failed {
                    v.reload_preview(Access::Quiet, cx);
                }
            }
            cx.notify();
        });
        cx.notify();
    }
}
