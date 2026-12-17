use super::geom::{GUTTER, RailGeom, card_group, subtree};
use super::mark::Inks;
use super::rows::{RailRow, RowKind};
use super::view::RailView;
use crate::ui::i18n::t;
use crate::ui::icons::Icon;
use crate::ui::kit;
use crate::ui::motion;
use crate::ui::shape::{self, Corner};
use crate::ui::theme::theme;
use crate::ui::tokens::Size;
use crate::ui::tokens::parts::Scrollbar;
use crate::ui::tokens::shell::SideTree;
use crate::vm::orbit::StatusFilter;
use crate::vm::prefs::RailMode;
use crate::vm::source::Conn;
use crate::vm::status::Status;
use core_vm::motion::{Ease, Token};
use gpui::{Animation, AnimationExt, AnyElement, App, Context, IntoElement, Pixels, Size as Area, Window, container_query, div, point, prelude::*};
use std::ops::Range;
use std::time::Instant;

pub struct Unfold {
    pub key: String,
    pub seq: usize,
    pub since: Instant,
}

pub fn own_radius(native: Pixels, other: Corner, cx: &App) -> Pixels {
    let (src, scheme) = theme(cx).id.source();
    if ui_base::theme::extra::native(src, scheme).is_some() { native } else { shape::radius(other, cx) }
}

fn works(row: &RailRow) -> bool {
    matches!(row.kind, RowKind::Session { status: Status::Working, .. } | RowKind::Agent { status: Status::Working, .. })
        || matches!(row.kind, RowKind::Worktree { status: Status::Working, .. } if !row.open)
}

impl RailView {
    pub(super) fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let vm = self.vm.read(cx);
        let waiting_first_data = matches!(vm.conn, Conn::Connecting) && !vm.received;
        if self.tree.session_count == 0 {
            if waiting_first_data {
                return kit::shimmer(5, cx).into_any_element();
            }
            if self.mode == RailMode::Icons {
                return div().into_any_element();
            }
            return kit::empty_state(Icon::Terminal, t(cx, "rail.empty.title"), t(cx, "rail.empty.body"), cx).into_any_element();
        }
        if self.rows.is_empty() && (self.is_filtering() || self.status_filter != StatusFilter::All) {
            return self.no_match(cx);
        }
        let draw = cx.processor(|this, area: Area<Pixels>, window, cx| this.tree(area, window, cx));
        container_query(move |area, window, cx| draw(area, window, cx)).into_any_element()
    }

    fn scrolled(&mut self, view: Pixels) -> Pixels {
        let max = (self.geom.total() - view).max(Size::NONE);
        let y = (-self.scroll.offset().y).clamp(Size::NONE, max);
        let Some(ix) = self.reveal.take() else { return y };
        let to = self.geom.reveal(ix, y, view).clamp(Size::NONE, max);
        self.scroll.set_offset(point(Size::NONE, -to));
        to
    }

    fn tree(&mut self, area: Area<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.inks = Inks::of(theme(cx));
        let y = self.scrolled(area.height);
        let opening = self.opening(cx);
        let slack = opening.as_ref().map_or(Size::NONE, |(block, _)| self.geom.get(block.end).top - self.geom.get(block.start).top);
        let range = self.geom.range(y, y + area.height + slack);
        self.sync_beat(self.rows[range.clone()].iter().any(works), window, cx);
        let icons = self.mode == RailMode::Icons;
        let (top, total) = (self.geom.get(range.start).top, self.geom.total());
        let mut col = div().absolute().top(top).left_0().right_0().flex().flex_col();
        match opening {
            Some((block, seq)) => {
                let cut = |ix: usize| ix.clamp(range.start, range.end);
                let (a, b) = (cut(block.start), cut(block.end));
                col = col.children(self.rows_of(range.start..a, window, cx));
                let full = self.geom.get(b).top - self.geom.get(a).top;
                let inner = div().flex_none().w_full().overflow_hidden().flex().flex_col().children(self.rows_of(a..b, window, cx));
                let anim = Animation::new(SideTree::UNFOLD).with_easing(Ease::Enter.curve());
                col = col.child(inner.with_animation(("rail-unfold", seq), anim, move |d, delta| d.h(full * delta))).children(self.rows_of(b..range.end, window, cx));
            }
            None => col = col.children(self.rows_of(range, window, cx)),
        }
        let mut sheet = div().relative().flex_none().h(total);
        if !icons {
            sheet = sheet.ml(GUTTER).mr(SideTree::SCROLL_LANE).children(self.active_card(cx));
        }
        let list = div().id("rail-list").debug_selector(|| "rail-tree.list".into()).size_full().overflow_x_hidden().overflow_y_scroll().track_scroll(&self.scroll).child(sheet.child(col));
        div().size_full().relative().child(list).children(self.thumb(y, area.height, cx)).into_any_element()
    }

    fn rows_of(&self, range: Range<usize>, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        range.map(|ix| self.render_row(ix, window, cx)).collect()
    }

    fn opening(&mut self, cx: &App) -> Option<(Range<usize>, usize)> {
        let u = self.unfold.as_ref()?;
        let live = u.since.elapsed() < SideTree::UNFOLD && motion::duration(&motion::prefs(cx), Token::Base).is_some();
        let ix = self.rows.iter().position(|r| r.key == u.key).filter(|_| live);
        let found = ix.map(|ix| (subtree(&self.rows, ix), u.seq));
        if found.is_none() {
            self.unfold = None;
        }
        found
    }

    fn active_card(&self, cx: &App) -> Option<AnyElement> {
        let ix = super::keys::row_index(&self.rows, self.selected.as_deref()?)?;
        let group = card_group(&self.rows, ix)?;
        let (first, last) = (self.geom.get(group.start), self.geom.get(group.end - 1));
        let card = div()
            .debug_selector(|| "rail-tree.card.active".into())
            .absolute()
            .left(SideTree::CARD_MARGIN)
            .right_0()
            .top(first.top)
            .h(last.end() - first.top)
            .rounded(own_radius(SideTree::CARD_RADIUS, Corner::Control, cx))
            .bg(theme(cx).extra.rail_selected);
        Some(card.into_any_element())
    }

    fn thumb(&self, y: Pixels, view: Pixels, cx: &App) -> Option<AnyElement> {
        let total = self.geom.total();
        if self.mode == RailMode::Icons || total <= view || view <= Scrollbar::THUMB_MIN {
            return None;
        }
        let h = (view * (view / total)).max(Scrollbar::THUMB_MIN);
        let top = (view - h) * (y / (total - view));
        let bar = div().absolute().top(top).right(Size::HAIRLINE).w(Scrollbar::THUMB).h(h).rounded_full().bg(theme(cx).extra.scroll_thumb);
        Some(bar.debug_selector(|| "rail-tree.thumb".into()).into_any_element())
    }
}

pub fn measure(rows: &[RailRow], mode: RailMode) -> RailGeom {
    RailGeom::of(rows, mode == RailMode::Icons)
}
