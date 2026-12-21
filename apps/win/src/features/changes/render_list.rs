use super::model::kind_tone;
use super::sections::{ListRow, Sec, in_sec, row_selected};
use super::view::ChangesView;
use crate::ui::i18n::{t, t_args};
use crate::ui::icons::Icon;
use crate::ui::kit::{self, Tone};
use crate::ui::theme::theme;
use crate::ui::tokens::{Radius, Size, Space, Type};
use crate::vm::git::GitDiffSide;
use gpui::{AnyElement, Context, FontWeight, IntoElement, SharedString, div, prelude::*};

fn tag(side: GitDiffSide, ix: usize) -> String {
    match side {
        GitDiffSide::Unstaged => ix.to_string(),
        GitDiffSide::Staged => format!("s{ix}"),
    }
}

impl ChangesView {
    pub(super) fn list_item(&self, rows: &[ListRow], rix: usize, cx: &mut Context<Self>) -> AnyElement {
        let chars = kit::path_chars(kit::side_width(self.side_panel(cx).width), Size::ICON * 6.0);
        match rows.get(rix).copied() {
            Some(ListRow::Head { sec, count }) => self.section_head(rix, sec, count, cx),
            Some(ListRow::File { ix, side }) => self.file_item(rix, ix, side, chars, cx).unwrap_or_else(|| div().into_any_element()),
            None => div().into_any_element(),
        }
    }

    fn row_counts(&self, side: GitDiffSide, path: &str) -> Option<(usize, usize)> {
        self.numstat.get(side, path).or_else(|| self.shown_counts().filter(|(p, _, _)| p == path && side == self.state.side).map(|(_, a, r)| (a, r)))
    }

    fn section_head(&self, rix: usize, sec: Sec, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let (hover, muted) = (theme(cx).extra.rail_hover, theme(cx).ink_muted);
        let collapsed = self.collapsed.has(sec);
        let (key, sel) = match sec {
            Sec::Conflicts => ("changes.section.conflicts", "chg-sec-c"),
            Sec::Changes => ("changes.section.changes", "chg-sec-u"),
            Sec::Staged => ("changes.side.staged", "chg-sec-s"),
        };
        let label = SharedString::from(t(cx, key).to_uppercase());
        let any = self.state.files.iter().any(|f| in_sec(f, sec) && !super::flow::is_conflict(f));
        let discard = (sec == Sec::Changes && any).then(|| {
            kit::icon_button("chg-discard-all", Icon::Undo, cx).debug_selector(|| "chg-discard-all".to_owned()).tooltip(kit::tip(t(cx, "changes.discardAll"))).on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.request_discard_all(cx)
            }))
        });
        let discard_staged = (sec == Sec::Staged && any).then(|| {
            kit::icon_button("chg-discard-staged", Icon::Undo, cx).debug_selector(|| "chg-discard-staged".to_owned()).tooltip(kit::tip(t(cx, "changes.discardStaged"))).on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.request_discard_staged(cx)
            }))
        });
        let action = match sec {
            Sec::Conflicts => None,
            Sec::Changes => any.then(|| {
                kit::icon_button("chg-stage-all", Icon::Plus, cx).debug_selector(|| "chg-stage-all".to_owned()).tooltip(kit::tip(t(cx, "changes.stageAll"))).on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.stage_all(true, cx)
                }))
            }),
            Sec::Staged => any.then(|| {
                kit::icon_button("chg-unstage-all", Icon::Minus, cx).debug_selector(|| "chg-unstage-all".to_owned()).tooltip(kit::tip(t(cx, "changes.unstageAll"))).on_click(cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.stage_all(false, cx)
                }))
            }),
        };
        let row = div()
            .id(("chg-sec", rix))
            .debug_selector(move || sel.to_owned())
            .h(Size::LOG_ROW)
            .w_full()
            .flex()
            .items_center()
            .gap(Space::XS)
            .pl(Space::MD)
            .pr(Space::XS)
            .rounded(Radius::TAG)
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .text_color(muted)
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_section(sec, cx)))
            .child(div().min_w_0().truncate().text_size(Type::XS).font_weight(FontWeight::SEMIBOLD).child(label))
            .child(div().flex_none().text_size(Type::X2S).child(SharedString::from(count.to_string())))
            .child(kit::icon(if collapsed { Icon::ChevronRight } else { Icon::ChevronDown }, Tone::Tertiary, cx))
            .child(div().flex_1())
            .children(discard)
            .children(discard_staged)
            .children(action);
        div().w_full().pt(Space::XL).pb(Space::XS).pl(Space::XS).pr(Space::XL).debug_selector(move || format!("{sel}-box")).child(row).into_any_element()
    }

    fn file_item(&self, rix: usize, ix: usize, side: GitDiffSide, chars: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.state.files.get(ix)?.clone();
        let sel = row_selected(&f, side, self.state.selected.as_deref(), self.state.side);
        let (p1, p2, p3) = (f.path.clone(), f.path.clone(), f.path.clone());
        let tip = match &f.old_path {
            Some(old) => format!("{}\n{}", f.path, t_args(cx, "changes.renamedFrom", &[("path", old.clone())])),
            None => f.path.clone(),
        };
        let staged_side = side == GitDiffSide::Staged;
        let (stage_icon, stage_key) = if staged_side { (Icon::Minus, "changes.unstage") } else { (Icon::Plus, "changes.stage") };
        let group = super::row::group_name(rix);
        let shown = super::row::actions_shown(sel);
        let stage = kit::icon_button(("chg-stage", rix), stage_icon, cx).tab_index(0).tooltip(kit::tip(t(cx, stage_key))).on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.stage_file(&p2, !staged_side, cx)
        }));
        let stage = super::row::reveal_on_hover(stage, group.clone(), shown);
        let discard = (!staged_side && f.unstaged && !super::flow::is_conflict(&f)).then(|| {
            let b = kit::icon_button(("chg-discard", rix), Icon::Undo, cx).tab_index(0).tooltip(kit::tip(t(cx, "changes.discard"))).on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.request_discard(&p3, cx)
            }));
            super::row::reveal_on_hover(b, group.clone(), shown)
        });
        let tone = kind_tone(f.kind);
        let id = tag(side, ix);
        let sel_of = |name: &str| SharedString::from(format!("chg-{name}-{id}"));
        let (file_sel, icon_sel, name_sel, actions_sel) = (sel_of("file"), sel_of("icon"), sel_of("name"), sel_of("actions"));
        let counts = self.row_counts(side, &f.path).and_then(|(a, r)| super::row::counts_el(&id, a, r, cx));
        Some(
            super::row::file_row(("chg-file", rix), group, sel, cx)
                .debug_selector(move || file_sel.to_string())
                .tooltip(kit::tip(SharedString::from(tip)))
                .child(div().flex_none().debug_selector(move || icon_sel.to_string()).child(kit::icon(Icon::for_file(&f.path), tone, cx)))
                .child(super::row::name_label(&f.path, chars, cx).debug_selector(move || name_sel.to_string()))
                .children(counts)
                .child(kit::strong(f.kind.letter(), tone, cx).w(Size::TAG).flex_none().text_center())
                .child(div().flex().flex_none().items_center().debug_selector(move || actions_sel.to_string()).child(stage).children(discard))
                .on_click(cx.listener(move |this, _, window, cx| this.pick_row(&p1, side, window, cx)))
                .into_any_element(),
        )
    }
}
