use super::common::Note;
use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{Dismiss, InputEvent, TextInput};
use crate::vm::channels::{self, ChannelEvent, Load, str_of};
use crate::vm::disk_organize::{self as org, Junk, Plan, Rule, State};
use gpui::{App, AppContext, Context, Entity, EventEmitter, FocusHandle, Focusable, Subscription, UniformListScrollHandle};
use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Sources,
    Rules,
    Plan,
    Runs,
    Junk,
}

pub(super) struct DraftRule {
    pub(super) kind: String,
    pub(super) value: Entity<TextInput>,
    pub(super) folder: Entity<TextInput>,
    _subs: [Subscription; 2],
}

pub struct OrganizeView {
    pub(super) state: Load<State>,
    pub(super) tab: Tab,
    pub(super) plan: Load<Plan>,
    pub(super) excluded: BTreeSet<String>,
    pub(super) junk: Load<Junk>,
    pub(super) picked: BTreeSet<String>,
    pub(super) drafts: Vec<DraftRule>,
    pub(super) note: Option<Note>,
    pub(super) busy: bool,
    pub(super) asking: bool,
    pub(super) plan_active: Option<usize>,
    pub(super) junk_active: Option<usize>,
    pub(super) plan_scroll: UniformListScrollHandle,
    pub(super) junk_scroll: UniformListScrollHandle,
    pub(super) focus: FocusHandle,
    state_gen: u64,
    pub(super) plan_gen: u64,
    pub(super) junk_gen: u64,
    _subs: Vec<Subscription>,
}

impl EventEmitter<Dismiss> for OrganizeView {}

impl Focusable for OrganizeView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl OrganizeView {
    pub fn new(cx: &mut Context<Self>) -> OrganizeView {
        let mut subs = Vec::new();
        if let Some(bus) = channels::bus(cx) {
            subs.push(cx.subscribe(&bus, |this: &mut OrganizeView, _, ev: &ChannelEvent, cx| {
                if ev.name == "ccm:organize-changed" {
                    this.load(cx);
                }
            }));
        }
        let mut v = OrganizeView {
            state: Load::Idle,
            tab: Tab::Sources,
            plan: Load::Idle,
            excluded: BTreeSet::new(),
            junk: Load::Idle,
            picked: BTreeSet::new(),
            drafts: Vec::new(),
            note: None,
            busy: false,
            asking: false,
            plan_active: None,
            junk_active: None,
            plan_scroll: UniformListScrollHandle::new(),
            junk_scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
            state_gen: 0,
            plan_gen: 0,
            junk_gen: 0,
            _subs: subs,
        };
        v.load(cx);
        v
    }

    pub fn state(&self) -> Option<&State> {
        self.state.ready()
    }

    pub fn plan(&self) -> Option<&Plan> {
        self.plan.ready()
    }

    pub fn junk(&self) -> Option<&Junk> {
        self.junk.ready()
    }

    pub fn tab(&self) -> Tab {
        self.tab
    }

    pub fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    pub fn busy(&self) -> bool {
        self.busy
    }

    pub fn excluded(&self) -> &BTreeSet<String> {
        &self.excluded
    }

    pub fn picked(&self) -> &BTreeSet<String> {
        &self.picked
    }

    pub fn set_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        self.note = None;
        cx.notify();
    }

    pub fn load(&mut self, cx: &mut Context<Self>) {
        self.state_gen += 1;
        let turn = self.state_gen;
        if self.state.ready().is_none() {
            self.state = Load::Loading;
        }
        channels::request(cx, "ccm:organize-state", Vec::new(), move |this, r, cx| {
            if this.state_gen != turn {
                return;
            }
            match r {
                Ok(v) if org::parse_state(&v).is_some() => this.apply_state(&v, cx),
                Ok(_) => this.state_failed(channels::ChannelError::Failed(t(cx, "disk.organize.err.other").to_string()), cx),
                Err(e) => this.state_failed(e, cx),
            }
            cx.notify();
        });
        cx.notify();
    }

    fn state_failed(&mut self, e: channels::ChannelError, cx: &mut Context<Self>) {
        if self.state.ready().is_some() {
            self.note = Some(Note::bad(t_args(cx, e.key(), &[("detail", e.detail())])));
        } else {
            self.state = Load::Failed(e);
        }
    }

    pub(super) fn apply_state(&mut self, v: &Value, cx: &mut Context<Self>) {
        let Some(next) = org::parse_state(v) else { return };
        self.state_gen += 1;
        let before = self.state.ready();
        let stale_plan = before.is_some_and(|s| s.source != next.source || s.mode != next.mode || s.kinds != next.kinds || s.rules != next.rules);
        if before.is_none_or(|s| s.rules != next.rules) {
            self.reset_drafts(&next.rules, cx);
        }
        if stale_plan {
            self.drop_plan();
        }
        self.state = Load::Ready(next);
    }

    pub(super) fn drop_plan(&mut self) {
        self.plan_gen += 1;
        self.plan = Load::Idle;
        self.plan_active = None;
        self.excluded.clear();
    }

    fn draft(&self, rule: &Rule, cx: &mut Context<Self>) -> DraftRule {
        let value = cx.new(|cx| TextInput::new(t(cx, "disk.organize.rules.value"), None, cx));
        let folder = cx.new(|cx| TextInput::new(t(cx, "disk.organize.rules.folder"), None, cx));
        value.update(cx, |i, cx| i.set_text(&rule.value, cx));
        folder.update(cx, |i, cx| i.set_text(&rule.folder, cx));
        let subs = [cx.subscribe(&value, |_, _, _: &InputEvent, cx| cx.notify()), cx.subscribe(&folder, |_, _, _: &InputEvent, cx| cx.notify())];
        DraftRule { kind: rule.kind.clone(), value, folder, _subs: subs }
    }

    fn reset_drafts(&mut self, rules: &[Rule], cx: &mut Context<Self>) {
        self.drafts = rules.iter().map(|r| self.draft(r, cx)).collect();
    }

    pub fn draft_rules(&self, cx: &App) -> Vec<Rule> {
        self.drafts.iter().map(|d| Rule { kind: d.kind.clone(), value: d.value.read(cx).text().to_owned(), folder: d.folder.read(cx).text().to_owned() }).collect()
    }

    pub fn rules_dirty(&self, cx: &App) -> bool {
        self.state().is_some_and(|s| s.rules != self.draft_rules(cx))
    }

    pub fn add_rule(&mut self, cx: &mut Context<Self>) {
        if self.drafts.len() < org::MAX_RULES {
            let d = self.draft(&Rule { kind: "ext".into(), ..Default::default() }, cx);
            self.drafts.push(d);
            cx.notify();
        }
    }

    pub fn set_rule(&mut self, i: usize, value: &str, folder: &str, cx: &mut Context<Self>) {
        let Some(d) = self.drafts.get(i) else { return };
        d.value.clone().update(cx, |x, cx| x.set_text(value, cx));
        d.folder.clone().update(cx, |x, cx| x.set_text(folder, cx));
        cx.notify();
    }

    pub fn cycle_rule_kind(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(d) = self.drafts.get_mut(i) {
            d.kind = org::next_of(&org::RULE_KINDS, &d.kind).to_owned();
            cx.notify();
        }
    }

    pub fn remove_rule(&mut self, i: usize, cx: &mut Context<Self>) {
        if i < self.drafts.len() {
            self.drafts.remove(i);
            cx.notify();
        }
    }

    pub fn save_rules(&mut self, cx: &mut Context<Self>) {
        let rules = self.draft_rules(cx);
        if self.rules_dirty(cx) && rules.iter().all(org::rule_valid) {
            self.patch(org::rules_patch(&rules), cx);
        }
    }

    pub(super) fn send(&mut self, channel: &'static str, arg: Value, done: impl FnOnce(&mut OrganizeView, Value, &mut Context<OrganizeView>) + 'static, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.note = None;
        channels::request(cx, channel, vec![arg], move |this, r, cx| {
            this.busy = false;
            match r {
                Ok(v) => done(this, v, cx),
                Err(e) => this.note = Some(Note::bad(t_args(cx, e.key(), &[("detail", e.detail())]))),
            }
            cx.notify();
        });
        cx.notify();
    }

    pub fn patch(&mut self, patch: Value, cx: &mut Context<Self>) {
        self.send("ccm:organize-settings", patch, |this, v, cx| this.apply_state(&v, cx), cx);
    }

    pub fn add_source(&mut self, kind: &'static str, cx: &mut Context<Self>) {
        self.send(
            "ccm:organize-add-source",
            json!(kind),
            |this, v, cx| {
                this.apply_state(&v, cx);
                if let Some(reason) = str_of(&v, "reason") {
                    this.note = Some(Note::bad(t_args(cx, "disk.organize.sourceBad", &[("reason", t(cx, org::error_key(reason)).to_string())])));
                }
            },
            cx,
        );
    }

    pub fn remove_source(&mut self, path: &str, cx: &mut Context<Self>) {
        self.send("ccm:organize-remove-source", json!(path), |this, v, cx| this.apply_state(&v, cx), cx);
    }
}
