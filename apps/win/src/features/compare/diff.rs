use crate::ui::i18n::{t, t_args};
use crate::ui::kit::{self, DiffItem, DiffModel, InlineOpts, RowPaint, SideMarks, SplitPaint};
use crate::ui::theme::theme;
use crate::ui::tokens::{Size, Space};
use core_vm::diff::{DiffFile, Side, SplitModel, SplitOpts, SplitRow};
use gpui::{AnyElement, App, IntoElement, ListAlignment, ListState, SharedString, div, list, prelude::*};
use std::sync::Arc;

pub struct Shown {
    pub model: DiffModel,
    pub split: SplitModel,
    pub marks: (SideMarks, SideMarks),
    pub pairs: Vec<kit::Pair>,
    pub binary: bool,
}

impl Shown {
    pub fn of(file: &DiffFile) -> Shown {
        let opts = InlineOpts { collapse: false, hunk_bars: true, ..InlineOpts::default() };
        let base = kit::diff_inline_base(file, &opts);
        let model = kit::diff_build_cached(file, &base, &opts, &[]);
        let split = core_vm::diff::split_model(file, &base.blocks, &SplitOpts { collapse: false, context: opts.context, expanded: Vec::new(), align: false });
        let marks = kit::side_marks(file, &base, &split);
        let pairs = kit::split_pair_rows(split.left.len(), split.right.len(), &split.frags);
        Shown { model, split, marks, pairs, binary: file.binary }
    }

    pub fn len(&self, two: bool) -> usize {
        if two { self.pairs.len() } else { self.model.items.len() }
    }
}

#[derive(Clone)]
pub struct DiffList {
    state: ListState,
    shown: Option<Arc<Shown>>,
    two: bool,
}

impl Default for DiffList {
    fn default() -> DiffList {
        DiffList { state: ListState::new(0, ListAlignment::Top, Size::PALETTE_LIST), shown: None, two: false }
    }
}

impl DiffList {
    pub fn set(&mut self, shown: Option<Arc<Shown>>) {
        self.shown = shown;
        self.reset();
    }

    pub fn shown(&self) -> Option<&Arc<Shown>> {
        self.shown.as_ref()
    }

    pub fn two(&self) -> bool {
        self.two
    }

    pub fn set_two(&mut self, two: bool) {
        self.two = two;
        self.reset();
    }

    fn reset(&self) {
        self.state.reset(self.shown.as_ref().map_or(0, |s| s.len(self.two)));
    }

    pub fn element(&self, cx: &App) -> AnyElement {
        let Some(shown) = self.shown.clone() else { return div().into_any_element() };
        if shown.binary {
            return kit::caption(t(cx, "x5.diff.binary"), cx).p(Space::MD).into_any_element();
        }
        let two = self.two;
        div()
            .size_full()
            .overflow_hidden()
            .child(list(self.state.clone(), move |ix, _, cx| if two { pair_row(&shown, ix, cx) } else { one_row(&shown, ix, cx) }).size_full())
            .into_any_element()
    }
}

fn one_row(shown: &Shown, ix: usize, cx: &mut App) -> AnyElement {
    match shown.model.items.get(ix) {
        Some(DiffItem::Row(r)) => {
            let paint = RowPaint { spans: &[], wrap: true, selected: false, current: false, action: None, text_sel: None };
            kit::diff_row(("x5-row", ix), r, paint, cx).into_any_element()
        }
        Some(DiffItem::Fold { count, .. }) => kit::fold_row(("x5-fold", ix), t_args(cx, "diff.fold", &[("count", count.to_string())]), cx).into_any_element(),
        Some(DiffItem::Gap { .. }) => kit::gap_row(("x5-gap", ix), div(), cx).into_any_element(),
        None => div().into_any_element(),
    }
}

fn pair_row(shown: &Shown, ix: usize, cx: &mut App) -> AnyElement {
    let Some(&(left, right)) = shown.pairs.get(ix) else { return div().into_any_element() };
    let line = theme(cx).extra.floating_line;
    let cell = |side: Side, row: Option<usize>, cx: &mut App| {
        let (rows, marks, prefix): (&[SplitRow], &SideMarks, &'static str) = match side {
            Side::Left => (&shown.split.left, &shown.marks.0, "x5-sl"),
            Side::Right => (&shown.split.right, &shown.marks.1, "x5-sr"),
        };
        let body = row.and_then(|r| rows.get(r).map(|data| (r, data))).map(|(r, data)| {
            let slice = marks.get(r).map_or(&[][..], Vec::as_slice);
            let label: Option<SharedString> = match data {
                SplitRow::Fold { count, .. } => Some(t_args(cx, "diff.fold", &[("count", count.to_string())])),
                _ => None,
            };
            let paint = SplitPaint { side, spans: &[], marks: slice, tint: true, current: false, action: None, label, text_sel: None, wrap: true, selected: false };
            kit::split_row((prefix, ix), data, paint, cx).into_any_element()
        });
        div().flex_1().min_w_0().overflow_hidden().children(body)
    };
    let a = cell(Side::Left, left, cx);
    let b = cell(Side::Right, right, cx);
    div().flex().w_full().gap(Space::XS).child(a).child(div().w(Size::HAIRLINE).flex_none().bg(line)).child(b).into_any_element()
}
