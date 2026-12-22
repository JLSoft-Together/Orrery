use super::data::{self, WtRow, error_key};
use super::view::{Busy, Note, WorktreeView};
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, ButtonKind, Tone};
use crate::ui::tokens::Space;
use crate::vm::channels::{Channels, hub};
use crate::vm::git_remote::{Access, OpError, call_repo};
use crate::vm::status::Status;
use gpui::{AnyElement, AppContext, Context, SharedString, div, prelude::*};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub path: String,
    pub root: String,
    pub branch: String,
    pub commands: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub paths: Vec<String>,
    pub items: Vec<Item>,
    pub kind: Busy,
}

type Refused = (String, OpError);

fn commands_of(hub: &dyn Channels, repo: &str, root: &str, branch: &str) -> Result<Vec<String>, OpError> {
    data::parse_cleanup_check(call_repo(hub, repo, data::CLEANUP, &data::cleanup_args(root, branch, false), Access::Ask))
}

pub fn check(hub: &dyn Channels, repo: &str, rows: &[WtRow]) -> Result<Vec<Item>, Refused> {
    let mut out = Vec::new();
    for r in rows {
        let Some(branch) = r.branch.clone() else { continue };
        let commands = commands_of(hub, repo, &r.root, &branch).map_err(|e| (r.path.clone(), e))?;
        if !commands.is_empty() {
            out.push(Item { path: r.path.clone(), root: r.root.clone(), branch, commands });
        }
    }
    Ok(out)
}

pub fn run(hub: &dyn Channels, repo: &str, items: &[Item]) -> Result<(), Refused> {
    for i in items {
        let refuse = |e: OpError| (i.path.clone(), e);
        if commands_of(hub, repo, &i.root, &i.branch).map_err(refuse)? != i.commands {
            return Err(refuse(OpError::new("changed")));
        }
        data::parse_cleanup_check(call_repo(hub, repo, data::CLEANUP, &data::cleanup_args(&i.root, &i.branch, true), Access::Ask)).map_err(refuse)?;
    }
    Ok(())
}

impl WorktreeView {
    pub fn offer(&self) -> Option<&Offer> {
        self.offer.as_ref()
    }

    pub(super) fn prepare_removal(&mut self, rows: Vec<WtRow>, kind: Busy, cx: &mut Context<Self>) {
        self.busy = Some(kind.clone());
        self.note = None;
        let (hub, repo) = (hub(cx), self.repo.clone());
        let task = cx.background_spawn(async move {
            let found = check(hub.as_ref(), &repo, &rows);
            (rows.into_iter().map(|r| r.path).collect::<Vec<_>>(), found)
        });
        cx.spawn(async move |this, cx| {
            let (paths, found) = task.await;
            let _ = this.update(cx, |v, cx| match found {
                Ok(items) if items.is_empty() => v.remove_paths(paths, cx),
                Ok(items) => {
                    v.busy = None;
                    v.offer = Some(Offer { paths, items, kind });
                    cx.notify();
                }
                Err(e) => v.stopped(e, cx),
            });
        })
        .detach();
        cx.notify();
    }

    pub fn cancel_cleanup(&mut self, cx: &mut Context<Self>) {
        if self.busy.is_none() {
            self.offer = None;
            cx.notify();
        }
    }

    pub fn confirm_cleanup(&mut self, cx: &mut Context<Self>) {
        if self.busy.is_some() {
            return;
        }
        let Some(offer) = self.offer.take() else { return };
        self.busy = Some(offer.kind);
        self.note = None;
        let (hub, repo) = (hub(cx), self.repo.clone());
        let task = cx.background_spawn(async move { run(hub.as_ref(), &repo, &offer.items).map(|()| offer.paths) });
        cx.spawn(async move |this, cx| {
            let done = task.await;
            let _ = this.update(cx, |v, cx| match done {
                Ok(paths) => v.remove_paths(paths, cx),
                Err(e) => v.stopped(e, cx),
            });
        })
        .detach();
        cx.notify();
    }

    fn stopped(&mut self, (path, e): Refused, cx: &mut Context<Self>) {
        let note = (!e.cancelled()).then_some(Note::Cleanup { path, error: e });
        self.settle(note, cx);
    }

    pub(super) fn offer_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let offer = self.offer.as_ref()?;
        let mut list = div().flex().flex_col().gap(Space::XS).min_w_0();
        for i in &offer.items {
            list = list.child(kit::caption(SharedString::from(i.path.clone()), cx).truncate());
            for c in &i.commands {
                list = list.child(kit::mono(SharedString::from(c.clone()), Tone::Secondary, cx));
            }
        }
        let actions = div()
            .flex()
            .items_center()
            .gap(Space::SM)
            .child(div().flex_1())
            .child(kit::button("w8-wt-clean-cancel", None, t(cx, "w8.wt.clean.cancel"), ButtonKind::Ghost, true, cx).on_click(cx.listener(|this, _, _, cx| this.cancel_cleanup(cx))))
            .child(
                kit::button("w8-wt-clean-run", Some(Icon::Trash), t(cx, "w8.wt.clean.run"), ButtonKind::Primary, true, cx)
                    .debug_selector(|| "w8-wt-clean-run".to_owned())
                    .on_click(cx.listener(|this, _, _, cx| this.confirm_cleanup(cx))),
            );
        Some(div().flex().flex_col().gap(Space::SM).px(Space::SM).child(kit::body(t(cx, "w8.wt.clean.head"), cx)).child(list).child(actions).into_any_element())
    }

    pub(super) fn cleanup_note(path: &str, e: &OpError, cx: &mut Context<Self>) -> (Icon, Tone, SharedString) {
        let why = match e.code.as_str() {
            "cleanup-failed" => t(cx, "w8.wt.clean.err.exit"),
            "changed" => t(cx, "w8.wt.clean.err.changed"),
            "config" => t(cx, "w8.wt.clean.err.config"),
            code => t(cx, error_key(code)),
        };
        let why = format!("{why} {}", e.detail.clone().unwrap_or_default());
        (Icon::Error, Tone::Status(Status::Error), t_args(cx, "w8.wt.clean.stopped", &[("path", path.to_owned()), ("why", why.trim().to_owned())]))
    }
}
