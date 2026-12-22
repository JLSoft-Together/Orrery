use crate::vm::status::Status;
use jiff::Timestamp;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

const HOUR: i64 = 3_600_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneState {
    Working,
    Waiting,
    Idle,
}

impl LaneState {
    pub const ALL: [LaneState; 3] = [LaneState::Working, LaneState::Waiting, LaneState::Idle];

    fn parse(s: &str) -> Option<LaneState> {
        LaneState::ALL.into_iter().find(|x| x.id() == s)
    }

    pub fn id(self) -> &'static str {
        match self {
            LaneState::Working => "working",
            LaneState::Waiting => "waiting",
            LaneState::Idle => "idle",
        }
    }

    pub fn status(self) -> Status {
        match self {
            LaneState::Working => Status::Working,
            LaneState::Waiting => Status::Waiting,
            LaneState::Idle => Status::Idle,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub from: i64,
    pub to: i64,
    pub state: LaneState,
    pub open: bool,
}

impl Segment {
    pub fn length(&self) -> i64 {
        (self.to - self.from).max(0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lane {
    pub id: String,
    pub title: String,
    pub segments: Vec<Segment>,
    pub current: Option<LaneState>,
    pub live: bool,
}

impl Lane {
    pub fn start(&self) -> i64 {
        self.segments.first().map_or(0, |s| s.from)
    }

    pub fn total(&self, state: LaneState) -> i64 {
        self.segments.iter().filter(|s| s.state == state).map(Segment::length).sum()
    }

    pub fn share(&self, state: LaneState) -> f32 {
        let sum: i64 = LaneState::ALL.iter().map(|s| self.total(*s)).sum();
        if sum > 0 { self.total(state) as f32 / sum as f32 } else { 0.0 }
    }

    pub fn active(&self) -> i64 {
        self.total(LaneState::Working) + self.total(LaneState::Waiting)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub start: i64,
    pub end: i64,
    pub step_hours: i64,
}

impl Span {
    pub fn make(first: i64, now: i64) -> Span {
        let start = first.div_euclid(HOUR) * HOUR;
        let end = (start + HOUR).max((now + HOUR - 1).div_euclid(HOUR) * HOUR);
        let hours = (end - start) / HOUR;
        let step_hours = if hours <= 6 { 1 } else if hours <= 12 { 2 } else { 3 };
        Span { start, end, step_hours }
    }

    pub fn fraction(&self, at: i64) -> f32 {
        let range = self.end - self.start;
        if range > 0 { ((at - self.start) as f64 / range as f64).clamp(0.0, 1.0) as f32 } else { 0.0 }
    }

    pub fn ticks(&self) -> Vec<i64> {
        (0..).map(|i| self.start + i * self.step_hours * HOUR).take_while(|t| *t <= self.end).collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    pub lanes: Vec<Lane>,
    pub span: Option<Span>,
    pub now: i64,
}

fn ms(s: &str) -> Option<i64> {
    s.parse::<Timestamp>().ok().map(|t| t.as_millisecond())
}

impl Timeline {
    pub fn parse(value: Option<&Value>, now: i64, titles: &HashMap<String, String>, live: &HashSet<String>) -> Timeline {
        let mut out = Timeline { now, ..Timeline::default() };
        let lanes = value.and_then(|v| v.get("lanes")).and_then(Value::as_array);
        for lane in lanes.into_iter().flatten() {
            let Some(id) = lane.get("id").and_then(Value::as_str) else { continue };
            let segments: Vec<Segment> = lane
                .get("segments")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|s| {
                    let from = ms(s.get("from")?.as_str()?)?;
                    let state = LaneState::parse(s.get("status")?.as_str()?)?;
                    let end = s.get("to").and_then(Value::as_str).and_then(ms);
                    Some(Segment { from, to: end.unwrap_or(now), state, open: s.get("to").is_none_or(Value::is_null) })
                })
                .collect();
            if segments.is_empty() {
                continue;
            }
            let title = titles.get(id).filter(|t| !t.is_empty()).cloned().unwrap_or_else(|| lane.get("title").and_then(Value::as_str).unwrap_or_default().to_owned());
            let current = segments.last().filter(|s| s.open).map(|s| s.state);
            out.lanes.push(Lane { id: id.to_owned(), title, segments, current, live: live.contains(id) });
        }
        out.lanes.sort_by_key(Lane::start);
        out.span = out.lanes.first().map(|l| Span::make(l.start(), now));
        out
    }

    pub fn overall(&self, state: LaneState) -> i64 {
        self.lanes.iter().map(|l| l.total(state)).sum()
    }

    pub fn active_rows(&self) -> Vec<usize> {
        let mut rows: Vec<usize> = (0..self.lanes.len()).filter(|i| self.lanes[*i].active() > 0).collect();
        rows.sort_by_key(|i| std::cmp::Reverse(self.lanes[*i].total(LaneState::Working)));
        rows
    }

    pub fn idle_only(&self) -> (usize, i64) {
        let list = self.lanes.iter().filter(|l| l.active() == 0);
        list.fold((0, 0), |(n, t), l| (n + 1, t + l.total(LaneState::Idle)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duration {
    None,
    UnderMinute,
    Minutes(i64),
    Hours(i64, i64),
}

pub fn duration(ms: i64) -> Duration {
    let min = (ms + 30_000) / 60_000;
    match min {
        ..=0 if ms > 0 => Duration::UnderMinute,
        ..=0 => Duration::None,
        1..=59 => Duration::Minutes(min),
        _ => Duration::Hours(min / 60, min % 60),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(s: &str) -> i64 {
        ms(s).unwrap()
    }

    #[test]
    fn lanes_close_open_segments_at_now_and_sort_by_start() {
        let v = json!({"day": "2026-12-22", "lanes": [
            {"id": "b", "title": "B", "segments": [{"from": "2026-12-22T11:00:00Z", "status": "idle"}]},
            {"id": "a", "title": "A", "segments": [
                {"from": "2026-12-22T09:30:00Z", "to": "2026-12-22T10:00:00Z", "status": "working"},
                {"from": "2026-12-22T10:00:00Z", "status": "waiting"},
                {"from": "bad", "status": "working"},
                {"from": "2026-12-22T10:00:00Z", "status": "unheard"}]},
            {"id": "c", "title": "C", "segments": []}]});
        let now = at("2026-12-22T12:10:00Z");
        let titles = HashMap::from([("a".to_owned(), "Renamed".to_owned())]);
        let t = Timeline::parse(Some(&v), now, &titles, &HashSet::from(["a".to_owned()]));
        assert_eq!(t.lanes.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        let a = &t.lanes[0];
        assert_eq!((a.title.as_str(), a.live, a.current), ("Renamed", true, Some(LaneState::Waiting)));
        assert_eq!(a.total(LaneState::Working), 30 * 60_000);
        assert_eq!(a.total(LaneState::Waiting), 130 * 60_000);
        assert!((a.share(LaneState::Working) - 0.1875).abs() < 1e-4);
        assert_eq!(t.active_rows(), [0]);
        assert_eq!(t.idle_only(), (1, 70 * 60_000));
        let span = t.span.unwrap();
        assert_eq!((span.start, span.end, span.step_hours), (at("2026-12-22T09:00:00Z"), at("2026-12-22T13:00:00Z"), 1));
        assert_eq!(span.ticks().len(), 5);
        assert_eq!(span.fraction(at("2026-12-22T11:00:00Z")), 0.5);
    }

    #[test]
    fn missing_or_wrong_data_is_an_empty_timeline() {
        for v in [None, Some(json!(null)), Some(json!({"lanes": 3}))] {
            let t = Timeline::parse(v.as_ref(), 0, &HashMap::new(), &HashSet::new());
            assert!(t.lanes.is_empty() && t.span.is_none());
        }
    }

    #[test]
    fn steps_widen_with_the_span_and_durations_round() {
        assert_eq!(Span::make(0, 7 * HOUR).step_hours, 2);
        assert_eq!(Span::make(0, 13 * HOUR).step_hours, 3);
        assert_eq!(Span::make(5, 5).end, HOUR);
        assert_eq!(duration(0), Duration::None);
        assert_eq!(duration(10_000), Duration::UnderMinute);
        assert_eq!(duration(90_000), Duration::Minutes(2));
        assert_eq!(duration(3_900_000), Duration::Hours(1, 5));
    }
}
