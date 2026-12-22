use super::code::{CodeLine, LineExt, LineTone};
use super::diff_line::diff_code_line;
use super::diff_line::flatten;
use super::diff_model::{DiffKind, byte_marks, trim_cr};
use super::diffview::{CURRENT_TINT, mark_color, select_color, tone_of};
use super::text::{Tone, caption, mono};
use crate::ui::syntax::Span;
use crate::ui::theme::{Theme, mix, theme};
use crate::ui::tokens::parts::CodeView;
use crate::ui::tokens::{Size, Space};
use core_vm::diff::{BlockType, DiffFile, Fragment, InlineBase, LineType, Side, SplitModel, SplitRow, map_row, mid_row, visible_fragments};
use gpui::{AnyElement, App, Div, ElementId, Hsla, PathBuilder, ScrollStrategy, SharedString, Stateful, UniformListScrollHandle, canvas, div, point, prelude::*, px};
use std::ops::Range;
use std::sync::Arc;

pub const GUTTER_W: f32 = 40.0;
pub const SAMPLES: usize = 12;
pub const SYNC_EPS: f32 = 0.5;
pub const SYNC_MIN_ROWS: f64 = 1.0;
pub const PAD_TINT: f32 = 0.05;
pub const MODIFIED_CURRENT_INK: f32 = 0.10;

pub type SideMarks = Vec<Vec<Range<usize>>>;

pub fn other(side: Side) -> Side {
    match side {
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

pub fn slot(side: Side) -> usize {
    match side {
        Side::Left => 0,
        Side::Right => 1,
    }
}

pub fn row_block(row: &SplitRow) -> Option<usize> {
    match row {
        SplitRow::Line { block, .. } => *block,
        SplitRow::Pad { block } => Some(*block),
        _ => None,
    }
}

pub fn frag_at(frags: &[Fragment], side: Side, idx: usize) -> Option<&Fragment> {
    let span = |f: &Fragment| match side {
        Side::Left => (f.l1_start, f.l1_end),
        Side::Right => (f.l2_start, f.l2_end),
    };
    let i = frags.partition_point(|f| span(f).1 <= idx);
    frags.get(i).filter(|f| span(f).0 <= idx)
}

pub fn revert_slot(f: &Fragment) -> (Side, usize) {
    if f.l2_end > f.l2_start { (Side::Right, f.l2_start) } else { (Side::Left, f.l1_start) }
}

pub fn revert_block_at(frags: &[Fragment], side: Side, idx: usize) -> Option<usize> {
    let f = frag_at(frags, side, idx)?;
    (revert_slot(f) == (side, idx)).then_some(f.block)
}

pub fn side_marks(file: &DiffFile, base: &InlineBase, split: &SplitModel) -> (SideMarks, SideMarks) {
    let mut left: SideMarks = vec![Vec::new(); split.left.len()];
    let mut right: SideMarks = vec![Vec::new(); split.right.len()];
    if base.marks.is_empty() {
        return (left, right);
    }
    for f in &split.frags {
        let Some(b) = base.blocks.get(f.block) else { continue };
        let Some(h) = file.hunks.get(b.hunk) else { continue };
        let of = |kind: LineType| -> Vec<usize> { (b.from..b.to.min(h.lines.len())).filter(|i| h.lines.get(*i).is_some_and(|l| l.kind == kind)).collect() };
        fill_marks(&mut left, &split.left, f.l1_start..f.l1_end, &of(LineType::Del), b.hunk, base);
        fill_marks(&mut right, &split.right, f.l2_start..f.l2_end, &of(LineType::Add), b.hunk, base);
    }
    (left, right)
}

fn fill_marks(out: &mut SideMarks, rows: &[SplitRow], range: Range<usize>, lines: &[usize], hunk: usize, base: &InlineBase) {
    let mut next = lines.iter();
    for r in range {
        let Some(SplitRow::Line { line, .. }) = rows.get(r) else { continue };
        let Some(i) = next.next() else { break };
        let Some(m) = base.marks.get(&(hunk, *i)) else { continue };
        if let Some(cell) = out.get_mut(r) {
            *cell = byte_marks(trim_cr(&line.text), m);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SyncPlan {
    pub drive: Option<Side>,
    pub last: [f32; 2],
    pub echo: [bool; 2],
}

pub fn plan_sync(last: [f32; 2], cur: [f32; 2], echo: [bool; 2], enabled: bool) -> SyncPlan {
    let mut base = last;
    for i in 0..2 {
        if echo[i] {
            base[i] = cur[i];
        }
    }
    let moved = [(cur[0] - base[0]).abs() > SYNC_EPS, (cur[1] - base[1]).abs() > SYNC_EPS];
    let drive = match (enabled, moved[0], moved[1]) {
        (true, true, false) => Some(Side::Left),
        (true, false, true) => Some(Side::Right),
        _ => None,
    };
    SyncPlan { drive, last: cur, echo: [false, false] }
}

pub fn sync_target(from: Side, from_top: f64, from_height: f64, lh: f64, frags: &[Fragment]) -> f64 {
    map_row(mid_row(from_top, from_height, lh), frags, from)
}

pub fn scroll_top(h: &UniformListScrollHandle) -> f32 {
    (-f32::from(h.0.borrow().base_handle.offset().y)).max(0.0)
}

pub fn scroll_height(h: &UniformListScrollHandle) -> f32 {
    f32::from(h.0.borrow().base_handle.bounds().size.height)
}

pub struct SplitScroll {
    pub left: UniformListScrollHandle,
    pub right: UniformListScrollHandle,
    last: [f32; 2],
    echo: [bool; 2],
    counts: [usize; 2],
}

impl Default for SplitScroll {
    fn default() -> Self {
        SplitScroll { left: UniformListScrollHandle::new(), right: UniformListScrollHandle::new(), last: [0.0; 2], echo: [false; 2], counts: [0; 2] }
    }
}

impl SplitScroll {
    pub fn handle(&self, side: Side) -> &UniformListScrollHandle {
        match side {
            Side::Left => &self.left,
            Side::Right => &self.right,
        }
    }

    pub fn set_counts(&mut self, left: usize, right: usize) {
        self.counts = [left, right];
    }

    pub fn lh() -> f32 {
        f32::from(CodeView::ROW)
    }

    pub fn center_on(&mut self, side: Side, row: usize) {
        let n = self.counts[slot(side)];
        if n == 0 {
            return;
        }
        self.handle(side).scroll_to_item(row.min(n - 1), ScrollStrategy::Center);
        self.echo[slot(side)] = true;
    }

    pub fn top(&self, side: Side) -> f32 {
        scroll_top(self.handle(side))
    }

    pub fn reveal(&self, side: Side, row: usize) {
        if row < self.counts[slot(side)] {
            self.handle(side).scroll_to_item(row, ScrollStrategy::Nearest);
        }
    }

    pub fn reveal_fragment(&mut self, f: &Fragment) {
        self.center_on(Side::Left, f.l1_start);
        self.center_on(Side::Right, f.l2_start);
    }

    pub fn reset(&mut self) {
        for side in [Side::Left, Side::Right] {
            if self.counts[slot(side)] > 0 {
                self.handle(side).scroll_to_item(0, ScrollStrategy::Top);
            }
            self.echo[slot(side)] = true;
        }
    }

    pub fn sync(&mut self, frags: &[Fragment], enabled: bool) {
        let cur = [scroll_top(&self.left), scroll_top(&self.right)];
        let plan = plan_sync(self.last, cur, self.echo, enabled);
        self.last = plan.last;
        self.echo = plan.echo;
        let Some(from) = plan.drive else { return };
        let to = other(from);
        let (height, lh) = (scroll_height(self.handle(from)), Self::lh());
        if height <= 0.0 {
            return;
        }
        let target = sync_target(from, f64::from(cur[slot(from)]), f64::from(height), f64::from(lh), frags);
        let now = mid_row(f64::from(scroll_top(self.handle(to))), f64::from(scroll_height(self.handle(to))), f64::from(lh));
        if (target - now).abs() < SYNC_MIN_ROWS {
            return;
        }
        self.center_on(to, target.max(0.0).floor() as usize);
    }
}

pub fn connector_points(f: &Fragment, lh: f64, top1: f64, top2: f64, w: f64) -> Vec<(f32, f32)> {
    let y1a = f.l1_start as f64 * lh - top1;
    let y1b = f.l1_end as f64 * lh - top1;
    let y2a = f.l2_start as f64 * lh - top2;
    let y2b = f.l2_end as f64 * lh - top2;
    let m = w / 2.0;
    let mut out = Vec::with_capacity((SAMPLES + 1) * 2);
    let mut curve = |p0: (f64, f64), p1: (f64, f64), p2: (f64, f64), p3: (f64, f64)| {
        for i in 0..=SAMPLES {
            let t = i as f64 / SAMPLES as f64;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            out.push(((a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0) as f32, (a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1) as f32));
        }
    };
    curve((0.0, y1a), (m, y1a), (m, y2a), (w, y2a));
    curve((w, y2b), (m, y2b), (m, y1b), (0.0, y1b));
    out
}

pub fn gutter_base(th: &Theme) -> Hsla {
    mix(th.surface, th.ink, PAD_TINT / 2.0)
}

pub fn connector_fill(kind: BlockType, current: bool, th: &Theme) -> Hsla {
    let e = &th.extra;
    let base = gutter_base(th);
    let pick = |tint: Hsla, strong: Hsla| flatten(base, if current { strong } else { tint });
    match kind {
        BlockType::Added => pick(e.diff_add_bg, e.diff_add_gutter),
        BlockType::Deleted => pick(e.diff_del_bg, e.diff_del_gutter),
        BlockType::Modified => {
            let both = mix(flatten(base, e.diff_del_bg), flatten(base, e.diff_add_bg), 0.5);
            if current { mix(both, th.ink, MODIFIED_CURRENT_INK) } else { both }
        }
    }
}

pub fn gutter_space() -> Div {
    div().w(px(GUTTER_W)).flex_none()
}

pub fn gutter(split: Arc<SplitModel>, scroll: &SplitScroll, current: Option<usize>, cx: &App) -> Div {
    let th = theme(cx);
    let kinds = [BlockType::Added, BlockType::Deleted, BlockType::Modified];
    let fills = kinds.map(|k| (connector_fill(k, false, th), connector_fill(k, true, th)));
    let (left, right) = (scroll.left.clone(), scroll.right.clone());
    let paint = canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (top1, top2) = (f64::from(scroll_top(&left)), f64::from(scroll_top(&right)));
            let (w, h, lh) = (f64::from(f32::from(b.size.width)), f64::from(f32::from(b.size.height)), f64::from(SplitScroll::lh()));
            for f in visible_fragments(&split.frags, lh, top1, top2, h) {
                let pts = connector_points(&f, lh, top1, top2, w);
                let mut p = PathBuilder::fill();
                let Some((x0, y0)) = pts.first() else { continue };
                p.move_to(point(b.origin.x + px(*x0), b.origin.y + px(*y0)));
                for (x, y) in &pts[1..] {
                    p.line_to(point(b.origin.x + px(*x), b.origin.y + px(*y)));
                }
                p.close();
                let pair = fills[kinds.iter().position(|k| *k == f.kind).unwrap_or(2)];
                let color = if Some(f.block) == current { pair.1 } else { pair.0 };
                if let Ok(path) = p.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .absolute()
    .size_full();
    div().relative().w(px(GUTTER_W)).h_full().flex_none().overflow_hidden().bg(gutter_base(th)).child(paint)
}

pub struct SplitPaint<'a> {
    pub side: Side,
    pub spans: &'a [Span],
    pub marks: &'a [Range<usize>],
    pub tint: bool,
    pub current: bool,
    pub action: Option<AnyElement>,
    pub label: Option<SharedString>,
    pub text_sel: Option<Range<usize>>,
    pub wrap: bool,
    pub selected: bool,
}

fn bare(id: ElementId) -> Stateful<Div> {
    div().id(id).w_full().min_w_full().h(CodeView::ROW).flex().flex_none().items_center().gap(Space::SM).px(Space::MD)
}

pub fn split_row(id: impl Into<ElementId>, row: &SplitRow, paint: SplitPaint<'_>, cx: &App) -> Stateful<Div> {
    let th = theme(cx);
    let id = id.into();
    let el = match row {
        SplitRow::Line { line, .. } => {
            let kind = match line.kind {
                LineType::Add => DiffKind::Add,
                LineType::Del => DiffKind::Del,
                _ => DiffKind::Ctx,
            };
            let number = match paint.side {
                Side::Left => line.old,
                Side::Right => line.new,
            };
            let gutters = [number.and_then(|n| u32::try_from(n).ok())];
            let tone = if paint.tint { tone_of(kind) } else { LineTone::Plain };
            let cl =
                CodeLine { gutters: &gutters, text: trim_cr(&line.text), tone, marks: paint.marks, current: None, spans: paint.spans, wrap: paint.wrap, selected: paint.selected };
            let select = paint.text_sel.filter(|r| r.start < r.end).map(|r| (r, select_color(th)));
            let ext = LineExt { lead: Some(paint.action), mark_color: if paint.tint { mark_color(kind, th) } else { None }, select };
            diff_code_line(id, cl, ext, cx)
        }
        SplitRow::Note { text } => diff_code_line(id, CodeLine::plain(&[None], text, LineTone::Meta), LineExt { lead: Some(None), ..LineExt::default() }, cx),
        SplitRow::Fold { count, .. } => {
            let label = paint.label.unwrap_or_else(|| SharedString::from(count.to_string()));
            let (bg, hover) = (th.hover.opacity(0.5), th.hover);
            bare(id).bg(bg).cursor_pointer().hover(move |s| s.bg(hover)).child(mono(SharedString::from("\u{22EF}"), Tone::Tertiary, cx)).child(caption(label, cx))
        }
        SplitRow::Gap => bare(id).child(mono(SharedString::from("\u{22EF}"), Tone::Tertiary, cx)),
        SplitRow::Pad { .. } => bare(id).bg(mix(th.surface, th.ink, PAD_TINT)).children(paint.action),
    };
    if !paint.current {
        return el;
    }
    let overlay = div().absolute().top_0().left_0().size_full().bg(th.accent.opacity(CURRENT_TINT));
    let bar = div().absolute().top_0().left_0().bottom_0().w(Size::HAIRLINE * 2.0).bg(th.accent);
    el.relative().child(overlay).child(bar)
}

#[cfg(test)]
mod tests;
