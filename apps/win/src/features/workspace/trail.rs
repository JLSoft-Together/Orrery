use super::layout::{TabKind, ToolTab};
use super::view::WorkspaceView;
use core_vm::nav::{MAX_TRAIL, Spot, Trail, trail_step, trail_visit};
use gpui::{App, Context, Window};

pub fn empty_trail() -> Trail {
    Trail { spots: Vec::new(), pos: 0.0 }
}

pub fn spot_of(root: &str, path: &str, line: Option<u32>) -> Spot {
    Spot { path: path.to_owned(), line: f64::from(line.unwrap_or(1).max(1)), cwd: Some(root.to_owned()) }
}

pub fn step_from(trail: &Trail, here: Option<Spot>, step: i32) -> Option<Trail> {
    let base = match here {
        Some(s) => trail_visit(trail, s, MAX_TRAIL),
        None => trail.clone(),
    };
    trail_step(&base, step)
}

impl WorkspaceView {
    pub(super) fn record_spot(&mut self, root: &str, path: &str, line: Option<u32>) {
        self.trail = trail_visit(&self.trail, spot_of(root, path, line), MAX_TRAIL);
    }

    pub fn active_location(&self, cx: &App) -> Option<(String, Option<u32>)> {
        let tab = self.layout.active_tab()?;
        self.panes.location(self.tools.get(&tab.id)?, cx)
    }

    pub fn trail(&self) -> &Trail {
        &self.trail
    }

    fn here(&self, cx: &App) -> Option<Spot> {
        let tab = self.layout.active_tab()?;
        let TabKind::Tool(ToolTab::Files { root }) = &tab.kind else { return None };
        let view = self.tools.get(&tab.id)?;
        let (path, line) = self.panes.location(view, cx)?;
        Some(spot_of(root, &path, line))
    }

    pub fn nav_step(&mut self, step: i32, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(next) = step_from(&self.trail, self.here(cx), step) else { return false };
        let Some(spot) = next.spots.get(next.pos.max(0.0) as usize).cloned() else { return false };
        let root = spot.cwd.clone().unwrap_or_default();
        self.trail = next;
        self.reveal_file(&root, &spot.path, Some(spot.line as u32), window, cx);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(path: &str, line: u32) -> Spot {
        spot_of("/r", path, Some(line))
    }

    fn trail_of(items: &[(&str, u32)]) -> Trail {
        let mut t = empty_trail();
        for (p, l) in items {
            t = trail_visit(&t, at(p, *l), MAX_TRAIL);
        }
        t
    }

    #[test]
    fn back_and_forward_walk_the_visited_spots() {
        let t = trail_of(&[("a.rs", 1), ("b.rs", 40), ("c.rs", 90)]);
        let back = step_from(&t, Some(at("c.rs", 90)), -1).expect("back");
        assert_eq!(back.spots[back.pos as usize].path, "b.rs");
        let again = step_from(&back, Some(at("b.rs", 40)), -1).expect("back again");
        assert_eq!(again.spots[again.pos as usize].path, "a.rs");
        assert!(step_from(&again, Some(at("a.rs", 1)), -1).is_none());
        let fwd = step_from(&again, Some(at("a.rs", 1)), 1).expect("forward");
        assert_eq!(fwd.spots[fwd.pos as usize].path, "b.rs");
    }

    #[test]
    fn a_spot_reached_outside_the_trail_becomes_the_new_head() {
        let t = trail_of(&[("a.rs", 1), ("b.rs", 40)]);
        let back = step_from(&t, Some(at("z.rs", 7)), -1).expect("back");
        assert_eq!(back.spots[back.pos as usize].path, "b.rs");
        assert!(step_from(&t, Some(at("z.rs", 7)), 1).is_none());
    }

    #[test]
    fn nothing_to_step_without_history_and_lines_near_each_other_merge() {
        assert!(step_from(&empty_trail(), None, -1).is_none());
        assert!(step_from(&empty_trail(), Some(at("a.rs", 3)), -1).is_none());
        let t = trail_of(&[("a.rs", 10), ("a.rs", 12)]);
        assert_eq!(t.spots.len(), 1);
    }
}
