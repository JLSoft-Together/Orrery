use crate::ui::theme::{mix, theme};
use gpui::{App, ElementId, IntoElement, RenderOnce, Window, div, prelude::*, px, relative};
use std::ops::Range;
use std::rc::Rc;

pub const MINIMAP_W: f32 = 72.0;
pub const MAX_BANDS: usize = 240;
pub const COLS: u16 = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinimapTone {
    Plain,
    Added,
    Removed,
    Match,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MinimapRow {
    pub indent: u16,
    pub len: u16,
    pub tone: MinimapTone,
}

impl MinimapRow {
    pub fn of_line(text: &str, tone: MinimapTone) -> MinimapRow {
        let body = text.trim_end();
        let lead = body.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum::<usize>();
        let len = body.chars().map(|c| if c == '\t' { 4 } else { 1 }).sum::<usize>();
        let cap = |n: usize| n.min(usize::from(COLS)) as u16;
        MinimapRow { indent: cap(lead), len: cap(len), tone }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    pub first: usize,
    pub indent: u16,
    pub len: u16,
    pub tone: MinimapTone,
}

fn rank(t: MinimapTone) -> u8 {
    match t {
        MinimapTone::Plain => 0,
        MinimapTone::Added | MinimapTone::Removed => 1,
        MinimapTone::Match => 2,
    }
}

pub fn bands(rows: &[MinimapRow], max: usize) -> Vec<Band> {
    if rows.is_empty() || max == 0 {
        return Vec::new();
    }
    let n = rows.len().min(max);
    (0..n)
        .map(|b| {
            let (from, to) = (b * rows.len() / n, ((b + 1) * rows.len() / n).max(b * rows.len() / n + 1));
            let slice = &rows[from..to.min(rows.len())];
            let tone = slice.iter().map(|r| r.tone).max_by_key(|t| rank(*t)).unwrap_or(MinimapTone::Plain);
            let longest = slice.iter().max_by_key(|r| r.len).copied().unwrap_or(slice[0]);
            Band { first: from, indent: longest.indent, len: longest.len, tone }
        })
        .collect()
}

pub fn viewport(visible: &Range<usize>, total: usize) -> (f32, f32) {
    if total == 0 {
        return (0.0, 1.0);
    }
    let top = visible.start.min(total) as f32 / total as f32;
    let h = (visible.end.min(total).saturating_sub(visible.start.min(total))) as f32 / total as f32;
    (top, h.clamp(0.02, 1.0 - top.min(0.98)))
}

type SeekFn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Minimap {
    id: ElementId,
    rows: Rc<Vec<MinimapRow>>,
    visible: Range<usize>,
    on_seek: Option<SeekFn>,
}

impl Minimap {
    pub fn new(id: impl Into<ElementId>, rows: Rc<Vec<MinimapRow>>, visible: Range<usize>) -> Minimap {
        Minimap { id: id.into(), rows, visible, on_seek: None }
    }

    pub fn on_seek(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Minimap {
        self.on_seek = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for Minimap {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let th = theme(cx);
        let list = bands(&self.rows, MAX_BANDS);
        let n = list.len().max(1) as f32;
        let (top, h) = viewport(&self.visible, self.rows.len());
        let ink = mix(th.surface, th.ink, 0.28);
        let color = |t: MinimapTone| match t {
            MinimapTone::Plain => ink,
            MinimapTone::Added => th.diff_add,
            MinimapTone::Removed => th.diff_del,
            MinimapTone::Match => th.focus,
        };
        let name = self.id.to_string();
        let mut root = div().id(self.id.clone()).debug_selector(move || name).relative().w(px(MINIMAP_W)).h_full().flex_none().overflow_hidden().bg(th.surface).border_l_1().border_color(th.line);
        for (i, b) in list.iter().enumerate() {
            let first = b.first;
            let seek = self.on_seek.clone();
            let cell = div()
                .id(("minimap-band", i))
                .absolute()
                .top(relative(i as f32 / n))
                .h(relative(1.0 / n))
                .left(relative(f32::from(b.indent) / f32::from(COLS)))
                .w(relative(f32::from(b.len.saturating_sub(b.indent).max(1)) / f32::from(COLS)))
                .child(div().size_full().rounded_sm().bg(color(b.tone)));
            let cell = match seek {
                Some(f) => cell.on_click(move |_, window, cx| f(first, window, cx)),
                None => cell,
            };
            root = root.child(cell);
        }
        let thumb = div().absolute().left_0().right_0().top(relative(top)).h(relative(h)).bg(th.fill).border_y_1().border_color(th.line_strong);
        root.child(thumb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(len: u16, tone: MinimapTone) -> MinimapRow {
        MinimapRow { indent: 0, len, tone }
    }

    #[test]
    fn row_of_line_counts_indent_and_caps() {
        let r = MinimapRow::of_line("\t  let x = 1;   ", MinimapTone::Plain);
        assert_eq!((r.indent, r.len), (6, 16));
        assert_eq!(MinimapRow::of_line(&"x".repeat(500), MinimapTone::Plain).len, COLS);
        assert_eq!(MinimapRow::of_line("", MinimapTone::Plain), row(0, MinimapTone::Plain));
    }

    #[test]
    fn small_file_one_band_per_row() {
        let rows = vec![row(3, MinimapTone::Plain); 10];
        let b = bands(&rows, MAX_BANDS);
        assert_eq!(b.len(), 10);
        assert_eq!(b[7].first, 7);
    }

    #[test]
    fn big_file_is_downsampled_and_keeps_strongest_tone() {
        let mut rows = vec![row(3, MinimapTone::Plain); 20_000];
        rows[10_000] = row(9, MinimapTone::Match);
        let b = bands(&rows, MAX_BANDS);
        assert_eq!(b.len(), MAX_BANDS);
        let hit = b.iter().find(|x| x.tone == MinimapTone::Match).expect("match band");
        assert!(hit.first <= 10_000 && 10_000 < hit.first + 20_000 / MAX_BANDS + 1);
        assert_eq!(hit.len, 9);
        assert!(bands(&[], 10).is_empty());
    }

    #[test]
    fn viewport_is_clamped() {
        assert_eq!(viewport(&(0..0), 0), (0.0, 1.0));
        let (t, h) = viewport(&(50..60), 100);
        assert!((t - 0.5).abs() < 1e-6 && (h - 0.1).abs() < 1e-6);
        let (_, h) = viewport(&(0..1), 100_000);
        assert!(h >= 0.02);
        let (t, h) = viewport(&(90..200), 100);
        assert!(t + h <= 1.0 + 1e-6);
    }
}
