use super::common::{column, failed_box, line, warn_box};
use super::organize::OrganizeView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, RowFn, VirtualList, middle_ellipsis};
use crate::ui::tokens::{Size, Space};
use crate::vm::channels::Load;
use crate::vm::disk_fmt::format_size;
use crate::vm::disk_organize::{self as org, Junk, Plan};
use crate::vm::status::Status;
use gpui::{Context, Div, SharedString, div, prelude::*};
use std::collections::BTreeSet;
use std::rc::Rc;

const NAME_MAX: usize = 48;
const PATH_MAX: usize = 68;

impl OrganizeView {
    pub(super) fn plan_tab(&self, cx: &mut Context<Self>) -> Div {
        match &self.plan {
            Load::Idle => column().child(kit::empty_state(Icon::List, t(cx, "disk.organize.noPlanTitle"), t(cx, "disk.organize.noPlanBody"), cx)),
            Load::Loading => column().child(kit::caption(t(cx, "disk.organize.planLoading"), cx)).child(div().h(Size::SHOT_H).child(kit::shimmer(8, cx).w_full())),
            Load::Failed(e) => {
                let text = t_args(cx, e.key(), &[("detail", e.detail())]);
                let view = cx.entity().downgrade();
                column().child(failed_box("org-plan-retry", text, move |_, _, cx| {
                    let _ = view.update(cx, |v, cx| v.preview(cx));
                }, cx))
            }
            Load::Ready(p) => self.plan_list(p, cx),
        }
    }

    fn plan_list(&self, p: &Plan, cx: &mut Context<Self>) -> Div {
        if let Some(e) = &p.error {
            return column().child(kit::field_error(t(cx, org::error_key(e)), cx));
        }
        if p.items.is_empty() {
            let body = if p.skipped > 0 { t_args(cx, "disk.organize.emptyPlanSkipped", &[("skipped", p.skipped.to_string())]) } else { t(cx, "disk.organize.emptyPlanBody") };
            return column().child(kit::empty_state(Icon::Done, t(cx, "disk.organize.emptyPlanTitle"), body, cx));
        }
        let (count, bytes) = p.kept(&self.excluded);
        let items = Rc::new(p.items.clone());
        let excluded: Rc<BTreeSet<String>> = Rc::new(self.excluded.clone());
        let off = t(cx, "disk.organize.excluded");
        let (shown, out) = (items.clone(), excluded.clone());
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| {
            let Some(i) = shown.get(ix) else { return div().into_any_element() };
            let skip = out.contains(&i.id);
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(Space::MD)
                .child(kit::checkbox(("org-item", ix), !skip, true, cx))
                .child(kit::truncate(SharedString::from(middle_ellipsis(&i.name, NAME_MAX))))
                .children(skip.then(|| kit::status_label(Status::Idle, off.clone(), cx)))
                .child(kit::caption(SharedString::from(middle_ellipsis(&i.folder, 20)), cx).flex_none())
                .child(kit::caption(SharedString::from(format_size(Some(i.size))), cx).flex_none())
                .into_any_element()
        });
        let view = cx.entity().downgrade();
        let list = VirtualList::new("organize-plan", items.len(), Size::OPTION, self.plan_scroll.clone(), row).state(self.plan_active, Rc::new(BTreeSet::new())).on_pick(move |ix, _, _, cx| {
            let _ = view.update(cx, |v, cx| v.toggle_item(ix, cx));
        });
        let full = self.plan_active.and_then(|i| p.items.get(i)).map(|i| t_args(cx, "disk.organize.moveLine", &[("name", i.name.clone()), ("folder", i.folder.clone()), ("target", i.target.clone())]));
        column()
            .child(kit::caption(t_args(cx, "disk.organize.planHint", &[("count", count.to_string()), ("skipped", p.skipped.to_string()), ("source", middle_ellipsis(&p.source, PATH_MAX))]), cx))
            .child(kit::caption(t_args(cx, "disk.organize.planSize", &[("size", format_size(Some(bytes)))]), cx))
            .child(div().h(Size::SHOT_H).child(list))
            .children(full.map(|f| kit::caption(f, cx)))
    }

    pub(super) fn junk_tab(&self, cx: &mut Context<Self>) -> Div {
        let col = column().child(kit::caption(t(cx, "disk.organize.junk.hint"), cx));
        match &self.junk {
            Load::Idle => col.child(kit::empty_state(Icon::Search, t(cx, "disk.organize.junk.title"), t(cx, "disk.organize.junk.idle"), cx)),
            Load::Loading => col.child(div().h(Size::SHOT_H).child(kit::shimmer(8, cx).w_full())),
            Load::Failed(e) => {
                let text = t_args(cx, e.key(), &[("detail", e.detail())]);
                let view = cx.entity().downgrade();
                col.child(failed_box("org-junk-retry", text, move |_, _, cx| {
                    let _ = view.update(cx, |v, cx| v.scan_junk(cx));
                }, cx))
            }
            Load::Ready(j) if !j.indexed => col.child(kit::empty_state(Icon::Disk, t(cx, "disk.organize.junk.title"), t(cx, "disk.organize.junk.notIndexed"), cx)),
            Load::Ready(j) if j.items.is_empty() => col.child(kit::empty_state(Icon::Done, t(cx, "disk.organize.junk.title"), t(cx, "disk.organize.junk.none"), cx)),
            Load::Ready(j) => col.child(self.junk_list(j, cx)),
        }
    }

    fn junk_list(&self, j: &Junk, cx: &mut Context<Self>) -> Div {
        let items = Rc::new(j.items.clone());
        let picked: Rc<BTreeSet<String>> = Rc::new(self.picked.clone());
        let labels = Rc::new([t(cx, "disk.organize.junk.empty"), t(cx, "disk.organize.junk.broken"), t(cx, "disk.organize.junk.unknown")]);
        let shown = items.clone();
        let row: RowFn = Rc::new(move |ix, _, _, _, cx| {
            let Some(i) = shown.get(ix) else { return div().into_any_element() };
            let (status, label) = match i.state.as_str() {
                "broken" => (Status::Error, labels[1].clone()),
                "unknown" => (Status::Unknown, labels[2].clone()),
                _ => (Status::Idle, labels[0].clone()),
            };
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(Space::MD)
                .child(kit::checkbox(("org-junk", ix), picked.contains(&i.path), true, cx))
                .child(kit::truncate(SharedString::from(middle_ellipsis(&i.path, PATH_MAX))))
                .child(kit::status_label(status, label, cx))
                .into_any_element()
        });
        let view = cx.entity().downgrade();
        let list = VirtualList::new("organize-junk", items.len(), Size::OPTION, self.junk_scroll.clone(), row).state(self.junk_active, Rc::new(BTreeSet::new())).on_pick(move |ix, _, _, cx| {
            let _ = view.update(cx, |v, cx| v.toggle_junk(ix, cx));
        });
        let full = self.junk_active.and_then(|i| j.items.get(i));
        column()
            .child(div().h(Size::SHOT_H).child(list))
            .children(full.map(|i| line().child(kit::caption(SharedString::from(i.path.clone()), cx)).children(i.target.clone().map(|x| kit::caption(t_args(cx, "disk.organize.junk.target", &[("path", x)]), cx)))))
            .children(j.truncated.then(|| warn_box(t(cx, "disk.organize.junk.truncated"), cx)))
    }
}
