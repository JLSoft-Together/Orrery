use super::layout::{FIRST_GROUP_WEIGHT, Group, Layout, MIN_GROUP_FRAC, Tab, TabId, TabKind, ViewMode};
use std::ops::Range;

pub const EDGE_FRAC: f32 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

pub fn side_at(x: f32, y: f32) -> Option<Side> {
    let near = [(x, Side::Left), (1.0 - x, Side::Right), (y, Side::Top), (1.0 - y, Side::Bottom)];
    near.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).filter(|n| n.0 < EDGE_FRAC).map(|n| n.1)
}

fn share(w: &[f32], seam: usize, frac: f32) -> Option<(f32, f32)> {
    let next = *w.get(seam + 1)?;
    let total: f32 = w.iter().sum();
    let before: f32 = w[..seam].iter().sum();
    let pair = w[seam] + next;
    let min = MIN_GROUP_FRAC * total;
    if pair <= 2.0 * min {
        return None;
    }
    let first = (frac.clamp(0.0, 1.0) * total - before).clamp(min, pair - min);
    ((first - w[seam]).abs() >= f32::EPSILON).then_some((first, pair - first))
}

impl Group {
    pub fn column(tabs: Vec<Tab>, weight: f32) -> Group {
        Group { tabs, active: 0, weight, below: false, height: 1.0 }
    }
}

impl Layout {
    pub fn columns(&self) -> Vec<Range<usize>> {
        let mut out: Vec<Range<usize>> = Vec::new();
        for (g, grp) in self.groups.iter().enumerate() {
            match out.last_mut() {
                Some(c) if grp.below => c.end = g + 1,
                _ => out.push(g..g + 1),
            }
        }
        out
    }

    pub fn column_of(&self, g: usize) -> Range<usize> {
        self.columns().into_iter().find(|c| c.contains(&g)).unwrap_or(self.groups.len()..self.groups.len())
    }

    pub(super) fn remove_group(&mut self, g: usize) {
        let gone = self.groups.remove(g);
        if !gone.below
            && let Some(next) = self.groups.get_mut(g).filter(|n| n.below)
        {
            next.below = false;
            next.weight = gone.weight;
        }
    }

    pub(super) fn insert_column(&mut self, at: usize, group: Group) -> usize {
        let mut at = at.min(self.groups.len());
        while self.groups.get(at).is_some_and(|g| g.below) {
            at += 1;
        }
        if self.columns().len() == 1 {
            self.groups[0].weight = FIRST_GROUP_WEIGHT;
        }
        self.groups.insert(at, group);
        self.focused = at;
        at
    }

    pub(super) fn insert_row(&mut self, on: usize, mut group: Group, above: bool) -> usize {
        let host = &mut self.groups[on];
        host.height /= 2.0;
        group.height = host.height;
        group.below = !above || host.below;
        group.weight = host.weight;
        if above {
            host.below = true;
        }
        let at = if above { on } else { on + 1 };
        self.groups.insert(at, group);
        self.focused = at;
        at
    }

    fn insert_at(&mut self, on: usize, side: Side, group: Group) -> usize {
        match side {
            Side::Left => self.insert_column(self.column_of(on).start, group),
            Side::Right => self.insert_column(self.column_of(on).end, group),
            Side::Top | Side::Bottom => self.insert_row(on, group, side == Side::Top),
        }
    }

    pub fn can_dock(&self, id: Option<TabId>, onto: usize) -> bool {
        let from = id.and_then(|id| self.position(id)).map(|p| p.0);
        let alone = from.is_some_and(|g| self.groups[g].tabs.len() == 1);
        onto < self.groups.len() && if alone { from != Some(onto) } else { self.groups.len() < self.max }
    }

    pub fn aim(&self, id: Option<TabId>, onto: usize, side: Option<Side>) -> Option<Option<Side>> {
        if side.is_some() && self.can_dock(id, onto) {
            return Some(side);
        }
        let home = id.and_then(|id| self.position(id)).is_some_and(|p| p.0 == onto);
        (!home && onto < self.groups.len()).then_some(None)
    }

    pub fn dock(&mut self, id: TabId, onto: usize, side: Side) -> bool {
        if !self.can_dock(Some(id), onto) {
            return false;
        }
        let Some((from, pos)) = self.position(id) else { return false };
        let Some(anchor) = self.groups[onto].tabs.iter().map(|t| t.id).find(|t| *t != id) else { return false };
        let src = &mut self.groups[from];
        let tab = src.tabs.remove(pos);
        if pos < src.active {
            src.active -= 1;
        }
        src.active = src.active.min(src.tabs.len().saturating_sub(1));
        if src.tabs.is_empty() {
            self.remove_group(from);
        }
        let on = self.position(anchor).map_or(0, |p| p.0);
        self.insert_at(on, side, Group::column(vec![tab], 1.0));
        true
    }

    pub fn dock_session(&mut self, session: &str, onto: usize, side: Side) -> Option<TabId> {
        if let Some((g, i)) = self.find_session(session) {
            let id = self.groups[g].tabs[i].id;
            return self.dock(id, onto, side).then_some(id);
        }
        self.open_at(TabKind::Session(session.to_owned()), onto, side)
    }

    pub(super) fn open_at(&mut self, kind: TabKind, onto: usize, side: Side) -> Option<TabId> {
        if !self.can_dock(None, onto) {
            return None;
        }
        let id = self.new_id();
        self.insert_at(onto, side, Group::column(vec![Tab { id, kind, mode: ViewMode::Terminal }], 1.0));
        Some(id)
    }

    pub fn split_down(&mut self, kind: TabKind) -> Option<TabId> {
        self.open_at(kind, self.focused, Side::Bottom)
    }

    pub fn split_below(&mut self, session: &str, kind: TabKind) -> Option<TabId> {
        let at = self.find_session(session).map_or(self.focused, |p| p.0);
        self.open_at(kind, at, Side::Bottom)
    }

    pub fn weights(&self) -> Vec<f32> {
        self.columns().into_iter().map(|c| self.groups[c.start].weight).collect()
    }

    pub fn apply_weights(&mut self, w: &[f32]) -> bool {
        let cols = self.columns();
        if w.len() != cols.len() || w.len() < 2 || w.iter().any(|x| !x.is_finite() || *x <= 0.0) {
            return false;
        }
        for (c, x) in cols.into_iter().zip(w) {
            self.groups[c.start].weight = *x;
        }
        true
    }

    pub fn resize_seam(&mut self, seam: usize, frac: f32) -> bool {
        let Some((a, b)) = share(&self.weights(), seam, frac) else { return false };
        let cols = self.columns();
        self.groups[cols[seam].start].weight = a;
        self.groups[cols[seam + 1].start].weight = b;
        true
    }

    pub fn reset_seam(&mut self, seam: usize) {
        let cols = self.columns();
        if let (Some(a), Some(b)) = (cols.get(seam).map(|c| c.start), cols.get(seam + 1).map(|c| c.start)) {
            let half = (self.groups[a].weight + self.groups[b].weight) / 2.0;
            self.groups[a].weight = half;
            self.groups[b].weight = half;
        }
    }

    pub fn resize_row(&mut self, lower: usize, frac: f32) -> bool {
        if !self.groups.get(lower).is_some_and(|g| g.below) {
            return false;
        }
        let col = self.column_of(lower);
        let heights: Vec<f32> = self.groups[col.clone()].iter().map(|g| g.height).collect();
        let Some((a, b)) = share(&heights, lower - 1 - col.start, frac) else { return false };
        self.groups[lower - 1].height = a;
        self.groups[lower].height = b;
        true
    }

    pub fn reset_row(&mut self, lower: usize) {
        if self.groups.get(lower).is_some_and(|g| g.below) {
            let half = (self.groups[lower - 1].height + self.groups[lower].height) / 2.0;
            self.groups[lower - 1].height = half;
            self.groups[lower].height = half;
        }
    }
}

#[cfg(test)]
#[path = "layout_rows_tests.rs"]
mod tests;
