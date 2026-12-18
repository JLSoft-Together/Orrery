use super::layout::ToolTab;
use crate::ui::icons::Icon;
use crate::ui::tokens::shell::SideRight;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SideTab {
    #[default]
    Changes,
    Files,
    Log,
}

impl SideTab {
    pub const ALL: [SideTab; 3] = [SideTab::Changes, SideTab::Files, SideTab::Log];

    pub fn id(self) -> &'static str {
        match self {
            SideTab::Changes => "changes",
            SideTab::Files => "files",
            SideTab::Log => "log",
        }
    }

    pub fn parse(s: &str) -> Option<SideTab> {
        SideTab::ALL.into_iter().find(|t| t.id() == s)
    }

    pub fn icon(self) -> Icon {
        match self {
            SideTab::Changes => Icon::Diff,
            SideTab::Files => Icon::File,
            SideTab::Log => Icon::Commit,
        }
    }

    pub fn label_key(self) -> &'static str {
        match self {
            SideTab::Changes => "tab.changes",
            SideTab::Files => "tab.files",
            SideTab::Log => "tab.log",
        }
    }

    pub fn tool(self, root: &str) -> ToolTab {
        let root = root.to_owned();
        match self {
            SideTab::Changes => ToolTab::Changes { repo: root },
            SideTab::Files => ToolTab::Files { root },
            SideTab::Log => ToolTab::Log { repo: root },
        }
    }
}

pub fn room(row: f32) -> f32 {
    (row - f32::from(SideRight::MAIN_MIN)).min(f32::from(SideRight::MAX))
}

pub fn fit(open: bool, want: f32, row: f32) -> Option<f32> {
    let room = room(row);
    let min = f32::from(SideRight::MIN);
    if !open || !room.is_finite() || room < min {
        return None;
    }
    Some(want.clamp(min, room))
}

pub fn clamp_width(w: f32, room: Option<f32>) -> f32 {
    let (min, max) = (f32::from(SideRight::MIN), f32::from(SideRight::MAX));
    let max = room.filter(|r| r.is_finite()).map_or(max, |r| r.clamp(min, max));
    if w.is_finite() { w.clamp(min, max) } else { f32::from(SideRight::W) }
}

pub fn labels(shown: f32) -> bool {
    shown >= f32::from(SideRight::LABELS_MIN)
}

pub fn remember<'a, T>(cache: &'a mut Vec<(SideTab, String, T)>, tab: SideTab, root: &str, make: impl FnOnce() -> T) -> &'a T {
    if let Some(i) = cache.iter().position(|(t, r, _)| *t == tab && r == root) {
        let hit = cache.remove(i);
        cache.push(hit);
    } else {
        cache.push((tab, root.to_owned(), make()));
        let over = cache.len().saturating_sub(SideRight::CACHE);
        cache.drain(..over);
    }
    let (_, _, v) = cache.last().expect("just pushed");
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_round_trip_and_unknown_ids_are_refused() {
        for t in SideTab::ALL {
            assert_eq!(SideTab::parse(t.id()), Some(t));
        }
        assert_eq!(SideTab::parse("nope"), None);
        assert_eq!(SideTab::default(), SideTab::Changes);
        assert_eq!(SideTab::Log.tool("/r"), ToolTab::Log { repo: "/r".into() });
    }

    #[test]
    fn the_sidebar_hides_before_the_card_gets_narrower_than_its_min() {
        assert_eq!(fit(true, 350.0, 960.0), Some(350.0));
        assert_eq!(fit(false, 350.0, 960.0), None);
        assert_eq!(fit(true, 350.0, 580.0), Some(260.0));
        assert_eq!(fit(true, 350.0, 540.0), Some(220.0));
        assert_eq!(fit(true, 350.0, 539.0), None);
        assert_eq!(fit(true, 100.0, 960.0), Some(220.0));
        assert_eq!(fit(true, 5000.0, 4000.0), Some(2000.0));
    }

    #[test]
    fn widths_clamp_to_min_room_and_max() {
        assert_eq!(clamp_width(100.0, None), 220.0);
        assert_eq!(clamp_width(500.0, Some(400.0)), 400.0);
        assert_eq!(clamp_width(500.0, Some(100.0)), 220.0);
        assert_eq!(clamp_width(f32::NAN, None), 350.0);
        assert_eq!(clamp_width(9000.0, None), 2000.0);
        assert!(labels(350.0) && !labels(260.0));
    }

    #[test]
    fn the_cache_keeps_the_newest_views_and_reuses_hits() {
        let mut c: Vec<(SideTab, String, usize)> = Vec::new();
        let mut made = 0;
        for i in 0..8 {
            remember(&mut c, SideTab::Files, &format!("/r{i}"), || {
                made += 1;
                i
            });
        }
        assert_eq!(c.len(), SideRight::CACHE);
        assert_eq!(c[0].1, "/r2");
        assert_eq!(*remember(&mut c, SideTab::Files, "/r3", || 99), 3);
        assert_eq!(c.last().map(|x| x.1.as_str()), Some("/r3"));
        assert_eq!(made, 8);
        assert_eq!(*remember(&mut c, SideTab::Log, "/r3", || 42), 42);
    }
}
