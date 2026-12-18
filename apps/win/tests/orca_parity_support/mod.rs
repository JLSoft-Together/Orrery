#![allow(dead_code)]

use gpui::{AnyElement, App, Bounds, Context, IntoElement, ParentElement, Pixels, Render, Styled, TestAppContext, VisualTestContext, Window, div, px, size};
use orrery_win::ui::theme::{Theme, ThemeId};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub enum Want {
    Eq(f32),
    AtLeast(f32),
    AtMost(f32),
    Within(f32, f32),
}

impl Want {
    fn holds(self, got: f32) -> bool {
        const TOL: f32 = 0.5;
        match self {
            Want::Eq(w) => (got - w).abs() <= TOL,
            Want::AtLeast(w) => got >= w - TOL,
            Want::AtMost(w) => got <= w + TOL,
            Want::Within(a, b) => got >= a - TOL && got <= b + TOL,
        }
    }

    fn label(self) -> String {
        match self {
            Want::Eq(w) => format!("{w}"),
            Want::AtLeast(w) => format!(">= {w}"),
            Want::AtMost(w) => format!("<= {w}"),
            Want::Within(a, b) => format!("{a}..{b}"),
        }
    }
}

pub struct Row {
    pub id: &'static str,
    pub got: Option<f32>,
    pub want: Want,
    pub orca: &'static str,
}

impl Row {
    pub fn passes(&self) -> bool {
        self.got.is_some_and(|g| self.want.holds(g))
    }
}

#[derive(Default)]
pub struct Sheet {
    rows: Vec<Row>,
}

pub const DEVIATIONS: &[(&str, &str)] = &[
    ("side-right.w", "chưa có sidebar phải: Changes, Files, Git log vẫn mở thành tab công cụ (SPEC-12 mục 1 số 6, OP3 ngoài phạm vi)"),
];

impl Sheet {
    pub fn check(&mut self, id: &'static str, got: Option<f32>, want: Want, orca: &'static str) {
        self.rows.push(Row { id, got, want, orca });
    }

    pub fn px(&mut self, id: &'static str, got: Pixels, want: Want, orca: &'static str) {
        self.check(id, Some(f32::from(got)), want, orca);
    }

    pub fn finish(self, title: &str) {
        let known: BTreeSet<&str> = DEVIATIONS.iter().map(|(id, _)| *id).collect();
        eprintln!("| {title} | Orrery | Orca | Kết quả | Nguồn Orca |");
        eprintln!("|---|---|---|---|---|");
        let mut wrong = Vec::new();
        for r in &self.rows {
            let got = r.got.map_or_else(|| "không có".to_owned(), |g| format!("{g}"));
            let state = match (r.passes(), known.contains(r.id)) {
                (true, false) => "đạt",
                (false, true) => "lệch (đã ghi)",
                (true, true) => "đạt nhưng còn trong danh sách lệch",
                (false, false) => "LỆCH CHƯA GHI",
            };
            eprintln!("| {} | {} | {} | {} | {} |", r.id, got, r.want.label(), state, r.orca);
            if r.passes() == known.contains(r.id) {
                wrong.push(format!("{} got {got} want {} ({state})", r.id, r.want.label()));
            }
        }
        assert!(wrong.is_empty(), "{title}: {wrong:#?}");
    }
}

type Draw = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().relative().child((self.0)(window, cx))
    }
}

pub fn stage(theme: ThemeId, cx: &mut TestAppContext, draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> &mut VisualTestContext {
    cx.update(|cx| cx.set_global(Theme::load(theme)));
    let (_, vcx) = cx.add_window_view(|_, _| Stage(Box::new(draw)));
    vcx.simulate_resize(size(px(1000.0), px(900.0)));
    vcx.run_until_parked();
    vcx
}

pub fn find(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    let name: &'static str = Box::leak(selector.to_owned().into_boxed_str());
    cx.debug_bounds(name)
}

pub fn h(cx: &mut VisualTestContext, selector: &str) -> Option<f32> {
    find(cx, selector).map(|b| f32::from(b.size.height))
}

pub fn w(cx: &mut VisualTestContext, selector: &str) -> Option<f32> {
    find(cx, selector).map(|b| f32::from(b.size.width))
}

pub fn gap(a: Option<Bounds<Pixels>>, b: Option<Bounds<Pixels>>, f: impl Fn(Bounds<Pixels>, Bounds<Pixels>) -> Pixels) -> Option<f32> {
    Some(f32::from(f(a?, b?)))
}
