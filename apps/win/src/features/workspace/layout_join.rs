use super::layout::{Layout, TabId};

impl Layout {
    pub fn join(&mut self, id: TabId, peers: &[TabId]) -> bool {
        let Some(from) = self.position(id) else { return false };
        let spots: Vec<(usize, usize)> = peers.iter().filter(|p| **p != id).filter_map(|p| self.position(*p)).collect();
        if spots.iter().any(|(g, i)| *g == from.0 && i.abs_diff(from.1) == 1) {
            return false;
        }
        let Some((g, i)) = spots.into_iter().max() else { return false };
        let in_use = self.active_tab().map(|t| t.id);
        let shown: Vec<TabId> = self.groups.iter().filter_map(|x| x.tabs.get(x.active)).map(|t| t.id).filter(|t| *t != id).collect();
        self.move_tab(id, g, i + 1);
        for t in shown.into_iter().chain(in_use) {
            if let Some((g, i)) = self.position(t) {
                self.groups[g].active = i;
            }
        }
        if let Some((g, _)) = in_use.and_then(|t| self.position(t)) {
            self.focused = g;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::layout::TabKind;
    use super::*;

    fn order(l: &Layout) -> Vec<Vec<TabId>> {
        l.groups.iter().map(|g| g.tabs.iter().map(|t| t.id).collect()).collect()
    }

    fn three() -> (Layout, TabId, TabId, TabId) {
        let mut l = Layout::default();
        let (a, b, c) = (l.open_session("a"), l.open_session("b"), l.open_session("c"));
        (l, a, b, c)
    }

    #[test]
    fn a_tab_joins_its_peer_and_the_tab_in_use_stays() {
        let (mut l, a, b, c) = three();
        l.activate(b);
        assert!(l.join(c, &[a, c]));
        assert_eq!(order(&l), vec![vec![a, c, b]]);
        assert_eq!(l.active_tab().map(|t| t.id), Some(b));
        assert!(!l.join(c, &[a]), "already next to it");
        assert!(!l.join(c, &[]));
    }

    #[test]
    fn crossing_groups_keeps_what_each_group_shows() {
        let (mut l, a, b, c) = three();
        let d = l.split_right(TabKind::Session("d".into()), 1.0).expect("split");
        l.activate(b);
        l.activate(d);
        assert!(l.join(b, &[d]));
        assert_eq!(order(&l), vec![vec![a, c], vec![d, b]]);
        assert_eq!((l.groups[1].active, l.active_tab().map(|t| t.id)), (0, Some(d)));
        assert!(l.join(d, &[a]));
        assert_eq!(order(&l), vec![vec![a, d, c], vec![b]]);
        assert_eq!(l.active_tab().map(|t| t.id), Some(d), "focus follows the tab in use");
    }

    #[test]
    fn an_emptied_group_goes_away() {
        let (mut l, a, b, c) = three();
        let d = l.split_right(TabKind::Session("d".into()), 1.0).expect("split");
        l.activate(a);
        assert!(l.join(d, &[c]));
        assert_eq!(order(&l), vec![vec![a, b, c, d]]);
        assert_eq!(l.active_tab().map(|t| t.id), Some(a));
    }
}
