use super::queue::{self, Refusal};
use crate::features::files::edit_model::{DiskView, EditNote, parse_view};
use crate::features::files::filehist::{DEADLINE, VersionDiff, tone_of};
use crate::features::files::view::{FilesView, Viewer};
use crate::ui::i18n::{I18n, t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, CodeLine, CodeScroll, Timer};
use crate::ui::syntax::{Lang, START, tokenize};
use crate::ui::tokens::Space;
use crate::vm::channels::{Reply, hub, request};
use crate::vm::diff::DiffRowKind;
use crate::vm::git_log::local_offset_min;
use crate::vm::status::Status;
use core_vm::diff::{TEXT_DIFF_CONTEXT, text_diff};
use core_vm::git_view::long_date_time;
use gpui::{AnyElement, App, AppContext, Context, IntoElement, Window, div, prelude::*};
use serde_json::{Value, json};
use std::time::Duration;

const APPLY_RETRY: Duration = Duration::from_millis(200);

pub(super) fn mark_shown<T: 'static>(path: Option<&str>, seen: Vec<String>, cx: &mut Context<T>) {
    let mut args = json!({"seen": seen, "live": queue::live_owners(cx)});
    if let Some(path) = path {
        args["path"] = json!(path);
    }
    request(cx, "ccm:draft-list", vec![args], |_: &mut T, _, _| {});
}

#[derive(Clone, Debug, PartialEq)]
pub struct DraftRow {
    pub path: String,
    pub root: String,
    pub owner: String,
    pub time: i64,
    pub seq: u64,
    pub changed: bool,
    pub missing: bool,
}

#[derive(Debug, PartialEq)]
pub enum Compare {
    Loading,
    Same,
    Ready(Box<VersionDiff>),
    Failed,
}

struct Scroll(CodeScroll);

struct Pending {
    path: String,
    owner: String,
    seq: u64,
    text: String,
    changed: bool,
}

impl Default for Scroll {
    fn default() -> Self {
        Scroll(CodeScroll::viewer())
    }
}

#[derive(Default)]
pub struct Offers {
    row: Option<DraftRow>,
    compare: Option<Compare>,
    confirm: bool,
    failed: bool,
    pending: Option<Pending>,
    wait: Timer,
    token: u64,
    code: Scroll,
    timer: Timer,
}

impl Offers {
    fn reset(&mut self) {
        self.row = None;
        self.compare = None;
        self.confirm = false;
        self.failed = false;
        self.token += 1;
        self.timer.cancel();
        self.wait.cancel();
    }
}

pub(super) fn parse_rows(reply: &Reply) -> Option<Vec<DraftRow>> {
    let v = reply.as_ref().ok().filter(|v| v.get("ok") == Some(&Value::Bool(true)))?;
    let text = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).map(str::to_owned);
    let flag = |r: &Value, k: &str| r.get(k).and_then(Value::as_bool).unwrap_or(false);
    Some(
        v.get("drafts")?
            .as_array()?
            .iter()
            .filter_map(|r| {
                Some(DraftRow { path: text(r, "path")?, root: text(r, "root")?, owner: text(r, "owner")?, time: r.get("time").and_then(Value::as_i64).unwrap_or(0), seq: r.get("seq").and_then(Value::as_u64).unwrap_or(0), changed: flag(r, "changed"), missing: flag(r, "missing") })
            })
            .collect(),
    )
}

pub(super) fn text_of(reply: &Reply) -> Option<String> {
    let v = reply.as_ref().ok().filter(|v| v.get("ok") == Some(&Value::Bool(true)))?;
    v.get("text").and_then(Value::as_str).map(str::to_owned)
}

pub(super) fn stamp(ms: i64, cx: &App) -> String {
    let code = if cx.global::<I18n>().locale() == ui_base::i18n::Locale::Vi { "vi" } else { "en" };
    long_date_time(ms, code, &local_offset_min)
}

impl FilesView {
    pub fn draft_offer(&self) -> Option<&DraftRow> {
        self.drafts.row.as_ref()
    }

    pub fn draft_compare(&self) -> Option<&Compare> {
        self.drafts.compare.as_ref()
    }

    pub(crate) fn draft_forget(&mut self) {
        self.drafts.reset();
        self.drafts.pending = None;
    }

    pub(crate) fn draft_drop_restore(&mut self) {
        self.drafts.pending = None;
    }

    pub fn draft_look(&mut self, cx: &mut Context<Self>) {
        self.drafts.reset();
        let Some(path) = self.open.clone() else { return };
        let mine = self.drafts.token;
        let args = json!({"path": path, "live": queue::live_owners(cx)});
        request(cx, "ccm:draft-list", vec![args], move |v: &mut FilesView, reply, cx| {
            if v.drafts.token == mine {
                v.drafts.row = parse_rows(&reply).and_then(|rows| rows.into_iter().find(|r| queue::offerable(&r.owner, cx)));
                if let Some(row) = &v.drafts.row {
                    mark_shown(Some(&row.path), vec![row.owner.clone()], cx);
                }
                cx.notify();
            }
        });
    }

    fn draft_current(&mut self, cx: &mut Context<Self>) -> Option<DraftRow> {
        let row = self.drafts.row.clone()?;
        if queue::offerable(&row.owner, cx) {
            return Some(row);
        }
        self.draft_look(cx);
        cx.notify();
        None
    }

    pub fn draft_discard(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.draft_current(cx) else { return };
        if !self.drafts.confirm {
            self.drafts.confirm = true;
            cx.notify();
            return;
        }
        queue::claim(&row.owner, cx);
        queue::push(queue::drop_job(&row.path, &row.owner, row.seq), cx);
        self.draft_look(cx);
        cx.notify();
    }

    pub fn draft_restore(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.draft_current(cx) else { return };
        let Some(path) = self.open.clone() else { return };
        let (mine, hub, live) = (self.drafts.token, hub(cx), queue::live_owners(cx));
        let task = cx.background_spawn(async move {
            let rows = parse_rows(&hub.call("ccm:draft-list", &[json!({"path": path, "live": live})]));
            let now = rows?.into_iter().find(|r| r.owner == row.owner)?;
            let text = text_of(&hub.call("ccm:draft-read", &[json!({"path": path, "owner": row.owner})]))?;
            Some(Pending { path, owner: row.owner, seq: now.seq, text, changed: now.changed })
        });
        cx.spawn(async move |this, cx| {
            let got = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.drafts.token != mine {
                    return;
                }
                match got {
                    Some(pending) => v.draft_put(pending, cx),
                    None => v.drafts.failed = true,
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn draft_put(&mut self, pending: Pending, cx: &mut Context<Self>) {
        self.drafts.pending = Some(pending);
        if self.edit.is_some() {
            self.draft_apply(cx);
            return;
        }
        self.begin_edit(cx);
        if !self.edit_busy {
            self.drafts.pending = None;
        }
    }

    pub(crate) fn draft_apply(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.drafts.pending.take() else { return };
        let Some(e) = self.edit.as_ref().filter(|e| e.path == p.path) else { return };
        if e.editor.read(cx).is_composing() {
            self.drafts.pending = Some(p);
            self.drafts.wait.set(cx, APPLY_RETRY, |v: &mut FilesView, cx| v.draft_apply(cx));
            return;
        }
        if !queue::offerable(&p.owner, cx) {
            self.draft_look(cx);
            cx.notify();
            return;
        }
        self.draft_flush(cx);
        let Some(e) = self.edit.as_mut() else { return };
        queue::claim(&p.owner, cx);
        e.draft.renew(cx);
        e.draft.replaces = Some((p.path, p.owner, p.seq));
        if p.changed {
            e.note = Some(EditNote::Conflict(e.mtime_ms));
        }
        e.editor.update(cx, |ed, cx| ed.replace_all(&p.text, cx));
        self.drafts.reset();
        cx.notify();
    }

    pub fn draft_toggle_compare(&mut self, cx: &mut Context<Self>) {
        if self.drafts.compare.take().is_some() {
            self.drafts.timer.cancel();
            cx.notify();
            return;
        }
        let Some(row) = self.drafts.row.clone() else { return };
        self.drafts.compare = Some(Compare::Loading);
        let (mine, hub) = (self.drafts.token, hub(cx));
        self.drafts.timer.set(cx, DEADLINE, move |v: &mut FilesView, cx| {
            if v.drafts.token == mine && v.drafts.compare == Some(Compare::Loading) {
                v.drafts.compare = Some(Compare::Failed);
                cx.notify();
            }
        });
        let task = cx.background_spawn(async move {
            let disk: Option<DiskView> = hub.call("ccm:read-file", &[json!(row.path)]).ok().and_then(|v| parse_view(&v)).filter(DiskView::is_text);
            let draft = text_of(&hub.call("ccm:draft-read", &[json!({"path": row.path, "owner": row.owner})]));
            let (Some(disk), Some(draft)) = (disk, draft) else { return Compare::Failed };
            let plain = |s: &str| s.replace("\r\n", "\n").replace('\r', "\n");
            let d = text_diff(&plain(&disk.text), &plain(&draft), "file", TEXT_DIFF_CONTEXT);
            if d.identical { Compare::Same } else { Compare::Ready(Box::new(VersionDiff::build(&row.path, &d.unified))) }
        });
        cx.spawn(async move |this, cx| {
            let built = task.await;
            let _ = this.update(cx, |v, cx| {
                if v.drafts.token != mine || v.drafts.compare != Some(Compare::Loading) {
                    return;
                }
                v.drafts.timer.cancel();
                if let Compare::Ready(d) = &built {
                    v.drafts.code.0.sync(d.rows.len());
                    v.drafts.code.0.resync(d.rows.len());
                }
                v.drafts.compare = Some(built);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn draft_offer_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let row = self.drafts.row.as_ref()?;
        if self.viewer != Viewer::Text {
            return None;
        }
        let key = match (self.drafts.failed, row.changed) {
            (true, _) => "files.draft.failed",
            (false, true) => "files.draft.changed",
            (false, false) => "files.draft.found",
        };
        let (status, icon) = if self.drafts.failed { (Status::Error, Icon::Error) } else { (Status::Waiting, Icon::Waiting) };
        let compare = if self.drafts.compare.is_some() { "files.draft.hide" } else { "files.draft.compare" };
        let discard = if self.drafts.confirm { "files.draft.discardConfirm" } else { "files.draft.discard" };
        Some(
            kit::banner(icon, status, cx)
                .id("files-draft")
                .debug_selector(|| "files-draft".into())
                .flex_wrap()
                .mx(Space::LG)
                .mb(Space::XS)
                .child(div().flex_1().min_w_0().child(t_args(cx, key, &[("time", stamp(row.time, cx))])))
                .child(kit::button("files-draft-restore", Some(Icon::History), t(cx, "files.draft.restore"), ButtonKind::Primary, true, cx).debug_selector(|| "files-draft-restore".into()).on_click(cx.listener(|this, _, _, cx| this.draft_restore(cx))))
                .child(kit::button("files-draft-compare", Some(Icon::Split), t(cx, compare), ButtonKind::Secondary, true, cx).debug_selector(|| "files-draft-compare".into()).on_click(cx.listener(|this, _, _, cx| this.draft_toggle_compare(cx))))
                .child(kit::button("files-draft-discard", Some(Icon::Close), t(cx, discard), ButtonKind::Danger, true, cx).debug_selector(|| "files-draft-discard".into()).on_click(cx.listener(|this, _, _, cx| this.draft_discard(cx))))
                .into_any_element(),
        )
    }

    fn draft_off_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let e = self.edit.as_ref().filter(|e| e.session.is_dirty())?;
        let key = match e.draft.refusal(cx)? {
            Refusal::Secret => "files.draft.off.secret",
            Refusal::TooLarge => "files.draft.off.large",
        };
        Some(kit::banner(Icon::Waiting, Status::Waiting, cx).debug_selector(|| "files-draft-off".into()).mx(Space::LG).mb(Space::XS).child(div().flex_1().min_w_0().child(t(cx, key))).into_any_element())
    }

    pub(crate) fn draft_banner(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (off, offer) = (self.draft_off_banner(cx), self.draft_offer_banner(cx));
        if off.is_none() && offer.is_none() {
            return None;
        }
        Some(div().flex().flex_col().children(off).children(offer).into_any_element())
    }

    fn draft_line(&mut self, ix: usize, cx: &mut Context<Self>) -> AnyElement {
        let Some(Compare::Ready(d)) = &self.drafts.compare else { return div().into_any_element() };
        let Some(r) = d.rows.get(ix) else { return div().into_any_element() };
        let gutters = [r.old_line, r.new_line];
        let code = matches!(r.kind, DiffRowKind::Added | DiffRowKind::Removed | DiffRowKind::Context);
        let spans = match self.open.as_deref().and_then(Lang::detect).filter(|_| code) {
            Some(l) => tokenize(l, &r.text, d.states.get(ix).copied().unwrap_or(START)).0,
            None => Vec::new(),
        };
        let line = CodeLine { gutters: &gutters, text: &r.text, tone: tone_of(r.kind), marks: &[], current: None, spans: &spans, wrap: false, selected: false };
        kit::diff_code_line(("files-draft-line", ix), line, kit::LineExt::default(), cx).into_any_element()
    }

    pub(crate) fn draft_diff(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.viewer != Viewer::Text {
            return None;
        }
        let body = match self.drafts.compare.as_ref()? {
            Compare::Loading => kit::shimmer(8, cx).p(Space::XL).into_any_element(),
            Compare::Same => kit::caption(t(cx, "files.draft.same"), cx).p(Space::LG).into_any_element(),
            Compare::Failed => kit::notice(t(cx, "files.draft.compareFailed"), cx).mx(Space::LG).into_any_element(),
            Compare::Ready(d) => {
                let widest = d.widest;
                let mut scroll = std::mem::take(&mut self.drafts.code);
                let view = kit::code_view("files-draft-diff", widest, false, &mut scroll.0, cx, |this: &mut FilesView, ix, _: &mut Window, cx| this.draft_line(ix, cx));
                self.drafts.code = scroll;
                view
            }
        };
        let legend = kit::caption(t(cx, "files.draft.legend"), cx).px(Space::LG).py(Space::XS);
        Some(div().debug_selector(|| "files-draft-diff".into()).flex_1().min_h_0().w_full().flex().flex_col().child(legend).child(body).into_any_element())
    }
}
