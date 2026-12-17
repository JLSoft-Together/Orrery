use crate::ui::icons::{Icon, sized};
use crate::ui::theme::{Theme, mix, readable};
use crate::ui::tokens::Size;
use crate::ui::tokens::shell::AgentMark;
use crate::vm::status::Status;
use gpui::{AnyElement, Bounds, Div, Hsla, IntoElement, PathBuilder, Pixels, Window, canvas, div, point, prelude::*};
use std::f32::consts::TAU;

const ARC: f32 = 0.25;
const POINTS: usize = 5;
pub const MIN_CONTRAST: f32 = 4.5;
const MARK_CONTRAST: f32 = 3.0;

pub fn mark_icon(status: Status) -> Icon {
    if status == Status::Waiting { Icon::Question } else { status.icon() }
}

fn over(bg: Hsla, c: Hsla) -> Hsla {
    mix(bg, Hsla { a: 1.0, ..c }, c.a)
}

pub fn mark_color(status: Status, th: &Theme) -> Hsla {
    let picked = over(over(th.chrome, th.extra.rail_selected), th.extra.rail_selected);
    let ink = match status {
        Status::Working => th.extra.working_mark,
        Status::Waiting => th.extra.question,
        Status::Done => th.ink_muted,
        other => other.color(th),
    };
    readable(ink, picked, MARK_CONTRAST)
}

const ALL: [Status; 7] = [Status::Waiting, Status::Error, Status::Working, Status::Idle, Status::Done, Status::Stale, Status::Unknown];

#[derive(Clone, Copy, Debug)]
pub struct Inks {
    pub quiet: Hsla,
    marks: [Hsla; ALL.len()],
}

impl Inks {
    pub fn of(th: &Theme) -> Inks {
        Inks { quiet: quiet_ink(th), marks: ALL.map(|s| mark_color(s, th)) }
    }

    pub fn mark(&self, status: Status) -> Hsla {
        self.marks[status as usize]
    }
}

pub fn quiet_ink(th: &Theme) -> Hsla {
    let card = over(th.chrome, th.extra.rail_selected);
    readable(readable(th.ink_muted, card, MIN_CONTRAST), over(card, th.fill), MIN_CONTRAST)
}

fn stroke(side: Pixels) -> Pixels {
    if side >= AgentMark::BOX_LG { AgentMark::STROKE_LG } else { AgentMark::STROKE }
}

fn arc(b: Bounds<Pixels>, turn: usize, side: Pixels, ink: Hsla, window: &mut Window) {
    let width = stroke(side);
    let (c, r) = (b.center(), (side - width) / 2.0);
    let from = turn as f32 / AgentMark::STEPS as f32 - ARC / 2.0;
    let mut p = PathBuilder::stroke(width);
    for i in 0..=POINTS {
        let a = (from + ARC * i as f32 / POINTS as f32) * TAU;
        let to = point(c.x + r * a.sin(), c.y - r * a.cos());
        if i == 0 { p.move_to(to) } else { p.line_to(to) }
    }
    if let Ok(path) = p.build() {
        window.paint_path(path, ink);
    }
}

fn ring(side: Pixels, width: Pixels, ink: Hsla) -> Div {
    div().size(side).flex_none().rounded_full().border(width).border_color(ink)
}

pub fn status_mark(status: Status, ink: Hsla, side: Pixels, turn: Option<usize>, name: &str) -> AnyElement {
    let tag = || format!("rail.mark.{name}");
    match (status, turn) {
        (Status::Working, Some(turn)) => {
            let spin = canvas(|_, _, _| (), move |b, _, window, _| arc(b, turn, side, ink, window)).size_full();
            ring(side, stroke(side), ink.opacity(AgentMark::TRACK)).debug_selector(tag).child(spin).into_any_element()
        }
        (Status::Working, None) => ring(side, stroke(side), ink).debug_selector(tag).into_any_element(),
        (Status::Idle, _) => ring(AgentMark::ERROR_DOT_LG, Size::HAIRLINE, ink).m((side - AgentMark::ERROR_DOT_LG) / 2.0).debug_selector(tag).into_any_element(),
        (other, _) => sized(mark_icon(other), ink, side).debug_selector(tag).into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{ThemeId, contrast_ratio};

    #[test]
    fn the_cached_inks_match_each_status() {
        for id in ThemeId::CORE {
            let th = Theme::load(id);
            let inks = Inks::of(&th);
            assert!(ALL.iter().all(|s| inks.mark(*s) == mark_color(*s, &th)));
        }
    }

    #[test]
    fn every_status_keeps_its_own_shape() {
        let mut names: Vec<&str> = ALL.iter().map(|s| mark_icon(*s).name()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), ALL.len());
        assert_eq!(mark_icon(Status::Waiting), Icon::Question);
    }

    #[test]
    fn marks_stay_visible_on_the_rail_and_on_the_selected_row() {
        for id in ThemeId::CORE {
            let th = Theme::load(id);
            let tint = |bg: Hsla| mix(bg, Hsla { a: 1.0, ..th.extra.rail_selected }, th.extra.rail_selected.a);
            for bg in [th.chrome, tint(th.chrome), tint(tint(th.chrome))] {
                for s in ALL {
                    let got = contrast_ratio(mark_color(s, &th), bg);
                    assert!(got >= 3.0, "{} {s:?}: {got}", id.as_str());
                }
            }
        }
    }
}
