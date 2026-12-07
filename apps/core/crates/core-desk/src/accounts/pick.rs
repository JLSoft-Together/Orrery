use std::collections::HashMap;

use super::store::{Store, PICK_AUTO};
use super::Provider;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub id: String,
    pub logged_in: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limit {
    pub used_pct: Option<f64>,
    pub week_pct: Option<f64>,
    pub resets_at: Option<f64>,
    pub hit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickError {
    Unknown,
    Io,
}

pub type Limits = HashMap<String, Limit>;

fn exhausted(l: &Limit, now_ms: f64) -> bool {
    let waiting = l.resets_at.is_none_or(|r| r > now_ms);
    (l.hit || l.used_pct.is_some_and(|p| p >= 100.0)) && waiting
}

fn rotated<'a>(list: &'a [Candidate], exclude: Option<&str>) -> Vec<&'a Candidate> {
    let start = exclude.and_then(|x| list.iter().position(|c| c.id == x)).map_or(0, |i| i + 1);
    list.iter().cycle().skip(start).take(list.len()).collect()
}

pub fn pick_target(accounts: &[Candidate], limits: &Limits, exclude: Option<&str>, now_ms: f64) -> Option<String> {
    let usable: Vec<&Candidate> = rotated(accounts, exclude)
        .into_iter()
        .filter(|c| c.logged_in && Some(c.id.as_str()) != exclude)
        .filter(|c| !limits.get(&c.id).is_some_and(|l| exhausted(l, now_ms)))
        .collect();
    let best = usable
        .iter()
        .filter_map(|c| limits.get(&c.id).and_then(|l| l.used_pct).map(|p| (*c, p, limits.get(&c.id).and_then(|l| l.week_pct).unwrap_or(0.0))))
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
    match best {
        Some((c, _, _)) => Some(c.id.clone()),
        None => usable.first().map(|c| c.id.clone()),
    }
}

pub fn set_pick(store: &Store, provider: Provider, pick: &str, accounts: &[Candidate], limits: &Limits, now_ms: f64) -> Result<(), PickError> {
    if !store.set_pick(provider, pick).map_err(|_| PickError::Io)? {
        return Err(PickError::Unknown);
    }
    if pick == PICK_AUTO {
        if let Some(target) = pick_target(accounts, limits, None, now_ms) {
            store.set_last_picked(provider, &target).map_err(|_| PickError::Io)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(id: &str, ok: bool) -> Candidate {
        Candidate { id: id.into(), logged_in: ok }
    }

    fn lim(pct: Option<f64>, hit: bool, resets: Option<f64>) -> Limit {
        Limit { used_pct: pct, week_pct: None, resets_at: resets, hit }
    }

    #[test]
    fn no_data_takes_next_after_excluded() {
        let list = [c("system", true), c("a", true), c("b", true)];
        let l = Limits::new();
        assert_eq!(pick_target(&list, &l, Some("system"), 0.0).as_deref(), Some("a"));
        assert_eq!(pick_target(&list, &l, Some("b"), 0.0).as_deref(), Some("system"));
        assert_eq!(pick_target(&list, &l, None, 0.0).as_deref(), Some("system"));
    }

    #[test]
    fn lowest_pct_wins_and_week_breaks_ties() {
        let list = [c("a", true), c("b", true), c("c", true)];
        let mut l = Limits::new();
        l.insert("a".into(), lim(Some(70.0), false, None));
        l.insert("b".into(), lim(Some(20.0), false, None));
        l.insert("c".into(), lim(Some(20.0), false, None));
        l.get_mut("b").unwrap().week_pct = Some(50.0);
        l.get_mut("c").unwrap().week_pct = Some(10.0);
        assert_eq!(pick_target(&list, &l, None, 0.0).as_deref(), Some("c"));
    }

    #[test]
    fn exhausted_until_reset_is_skipped() {
        let list = [c("a", true), c("b", true)];
        let mut l = Limits::new();
        l.insert("a".into(), lim(None, true, Some(2_000.0)));
        assert_eq!(pick_target(&list, &l, None, 1_000.0).as_deref(), Some("b"));
        assert_eq!(pick_target(&list, &l, None, 3_000.0).as_deref(), Some("a"));
        l.insert("a".into(), lim(Some(100.0), false, Some(2_000.0)));
        assert_eq!(pick_target(&list, &l, None, 1_000.0).as_deref(), Some("b"));
        l.insert("a".into(), lim(None, true, None));
        assert_eq!(pick_target(&list, &l, None, 1_000.0).as_deref(), Some("b"));
    }

    #[test]
    fn logged_out_and_excluded_never_picked() {
        let list = [c("a", false), c("b", true)];
        let l = Limits::new();
        assert_eq!(pick_target(&list, &l, None, 0.0).as_deref(), Some("b"));
        assert_eq!(pick_target(&list, &l, Some("b"), 0.0), None);
    }

    #[test]
    fn nobody_left_is_none() {
        let list = [c("a", true), c("b", true)];
        let mut l = Limits::new();
        l.insert("a".into(), lim(None, true, Some(9_000.0)));
        l.insert("b".into(), lim(Some(100.0), false, Some(9_000.0)));
        assert_eq!(pick_target(&list, &l, None, 1.0), None);
        assert_eq!(pick_target(&[], &l, None, 1.0), None);
    }

    #[test]
    fn data_beats_no_data() {
        let list = [c("a", true), c("b", true)];
        let mut l = Limits::new();
        l.insert("b".into(), lim(Some(90.0), false, None));
        assert_eq!(pick_target(&list, &l, None, 0.0).as_deref(), Some("b"));
    }
}
