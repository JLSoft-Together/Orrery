use super::rows::{RailRow, RowKind};
use crate::ui::kit;
use crate::ui::tokens::shell::SideTree;
use crate::ui::tokens::{Size, Space, Type};
use gpui::Pixels;
use std::ops::Range;

pub const GUTTER: Pixels = Space::XS;
pub const META_H: Pixels = Type::X3S_LINE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowBox {
    pub top: Pixels,
    pub h: Pixels,
    pub gap: Pixels,
}

impl RowBox {
    pub fn end(&self) -> Pixels {
        self.top + self.h + self.gap
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RailGeom {
    rows: Vec<RowBox>,
}

fn is_child(row: Option<&RailRow>) -> bool {
    row.is_some_and(|r| matches!(r.kind, RowKind::Session { .. } | RowKind::Agent { .. }))
}

fn measure(row: &RailRow, next: Option<&RailRow>, icons: bool) -> (Pixels, Pixels) {
    if icons {
        return (SideTree::PROJECT_H, Space::XXS);
    }
    match &row.kind {
        RowKind::Machine { .. } => (SideTree::HOST_H, Space::XS),
        RowKind::Project { .. } => (SideTree::PROJECT_H, Size::NONE),
        RowKind::Worktree { .. } => {
            let head = Size::HAIRLINE + SideTree::CARD_PAD_Y + Type::BASE_LINE + SideTree::CARD_PAD_Y;
            if is_child(next) { (head, Size::NONE) } else { (head + META_H + SideTree::CARD_PAD_Y + Size::HAIRLINE, Size::NONE) }
        }
        RowKind::Session { .. } | RowKind::Agent { .. } => {
            let gap = if is_child(next) { Space::XXS } else { SideTree::CARD_PAD_Y + Size::HAIRLINE };
            (SideTree::AGENT_H, gap)
        }
    }
}

impl RailGeom {
    pub fn of(rows: &[RailRow], icons: bool) -> RailGeom {
        let mut top = Size::NONE;
        let rows = rows
            .iter()
            .enumerate()
            .map(|(ix, r)| {
                let (h, gap) = measure(r, rows.get(ix + 1), icons);
                let b = RowBox { top, h, gap };
                top = b.end();
                b
            })
            .collect();
        RailGeom { rows }
    }

    pub fn total(&self) -> Pixels {
        self.rows.last().map_or(Size::NONE, RowBox::end)
    }

    pub fn get(&self, ix: usize) -> RowBox {
        self.rows.get(ix).copied().unwrap_or(RowBox { top: self.total(), h: SideTree::AGENT_H, gap: Size::NONE })
    }

    pub fn range(&self, from: Pixels, to: Pixels) -> Range<usize> {
        let start = self.rows.partition_point(|r| r.end() <= from);
        let end = self.rows.partition_point(|r| r.top < to);
        start..end.max(start)
    }

    pub fn reveal(&self, ix: usize, scrolled: Pixels, view: Pixels) -> Pixels {
        let r = self.get(ix);
        if r.top < scrolled || r.h > view {
            r.top
        } else if r.top + r.h > scrolled + view {
            r.top + r.h - view
        } else {
            scrolled
        }
    }
}

pub fn card_group(rows: &[RailRow], ix: usize) -> Option<Range<usize>> {
    let start = rows.get(..=ix)?.iter().rposition(|r| matches!(r.kind, RowKind::Worktree { .. }))?;
    let len = rows[start + 1..].iter().take_while(|r| is_child(Some(r))).count();
    (start + len >= ix).then_some(start..start + 1 + len)
}

pub fn subtree(rows: &[RailRow], ix: usize) -> Range<usize> {
    let Some(row) = rows.get(ix) else { return ix..ix };
    let len = rows[ix + 1..].iter().take_while(|r| r.depth > row.depth).count();
    ix + 1..ix + 1 + len
}

pub fn session_avail(width: Pixels, depth: u8, foldable: bool) -> Pixels {
    let gap = SideTree::AGENT_GAP;
    let lead = kit::indent(depth) + crate::ui::tokens::shell::AgentMark::BOX_LG + gap + SideTree::STATUS_ICON + gap;
    let fold = if foldable { Size::ICON + gap } else { Size::NONE };
    let tail = gap + Size::AGE + fold + SideTree::AGENT_PAD_X + SideTree::CARD_PAD_RIGHT + SideTree::SCROLL_LANE + Size::HAIRLINE;
    width - lead - tail
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::rail::rows::{flatten, toggle};
    use crate::vm::fixture::snapshot;
    use crate::vm::state::MonitorState;
    use crate::vm::tree::build;
    use std::collections::HashSet;

    fn rows(folded: &HashSet<String>) -> Vec<RailRow> {
        let now: jiff::Timestamp = "2026-12-15T10:00:00Z".parse().expect("ts");
        flatten(&build(&MonitorState::from_snapshot(snapshot(now)), now), folded)
    }

    fn at(v: f32) -> Pixels {
        Pixels::from(v)
    }

    #[test]
    fn each_kind_has_its_own_height_and_rows_never_overlap() {
        let r = rows(&HashSet::new());
        let g = RailGeom::of(&r, false);
        for (ix, row) in r.iter().enumerate() {
            let b = g.get(ix);
            let want = match row.kind {
                RowKind::Machine { .. } => 32.0,
                RowKind::Project { .. } => 28.0,
                RowKind::Worktree { .. } => 33.0,
                _ => 24.0,
            };
            assert_eq!(b.h, at(want), "{}", row.key);
            assert_eq!(g.get(ix + 1).top, b.end());
        }
        assert_eq!(g.total(), g.get(r.len() - 1).end());
    }

    #[test]
    fn a_folded_worktree_card_has_two_lines() {
        let mut folded = HashSet::new();
        let all = rows(&folded);
        let key = all.iter().find(|r| matches!(r.kind, RowKind::Worktree { .. })).expect("worktree").key.clone();
        toggle(&mut folded, &key);
        let r = rows(&folded);
        let ix = r.iter().position(|x| x.key == key).expect("card");
        assert_eq!(RailGeom::of(&r, false).get(ix).h, at(54.0));
    }

    #[test]
    fn the_range_covers_exactly_the_rows_on_screen() {
        let r = rows(&HashSet::new());
        let g = RailGeom::of(&r, false);
        assert_eq!(g.range(at(0.0), g.total()), 0..r.len());
        let (from, to) = (g.get(2).top + at(1.0), g.get(4).top + at(1.0));
        assert_eq!(g.range(from, to), 2..5);
        assert_eq!(g.range(g.get(3).top, g.get(4).top), 3..4);
        assert!(g.range(g.total() + at(50.0), g.total() + at(90.0)).is_empty());
        assert!(RailGeom::default().range(at(0.0), at(100.0)).is_empty());
    }

    #[test]
    fn reveal_moves_only_as_far_as_needed() {
        let r = rows(&HashSet::new());
        let g = RailGeom::of(&r, false);
        let view = at(60.0);
        assert_eq!(g.reveal(0, at(0.0), view), at(0.0));
        let last = r.len() - 1;
        assert_eq!(g.reveal(last, at(0.0), view), g.get(last).top + g.get(last).h - view);
        assert_eq!(g.reveal(1, g.get(3).top, view), g.get(1).top);
    }

    #[test]
    fn the_card_group_is_the_worktree_and_its_sessions() {
        let r = rows(&HashSet::new());
        let s = r.iter().position(|x| matches!(x.kind, RowKind::Session { .. })).expect("session");
        let g = card_group(&r, s).expect("group");
        assert!(g.contains(&s) && matches!(r[g.start].kind, RowKind::Worktree { .. }));
        assert!(r[g.start + 1..g.end].iter().all(|x| is_child(Some(x))));
        assert_eq!(card_group(&r, 0), None);
        assert_eq!(card_group(&r, 999), None);
        assert_eq!(subtree(&r, g.start), g.start + 1..g.end);
        assert_eq!(subtree(&r, 0), 1..r.len());
    }
}
