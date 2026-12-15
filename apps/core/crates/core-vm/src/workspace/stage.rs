use serde::{Deserialize, Serialize};

use super::layout::LBox;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WsMode {
    Stage,
    Grid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StageSeg {
    #[serde(rename = "1")]
    One,
    #[serde(rename = "2")]
    Two,
    #[serde(rename = "grid")]
    Grid,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagePair {
    pub left: Option<String>,
    pub right: Option<String>,
}

pub const MODE_KEY: &str = "ccm.ws.layoutMode";
pub const COUNT_KEY: &str = "ccm.ws.stageCount";
pub const PAIR_KEY: &str = "ccm.ws.stagePair";

pub fn parse_mode(raw: Option<&str>) -> WsMode {
    if raw == Some("grid") {
        WsMode::Grid
    } else {
        WsMode::Stage
    }
}

pub fn parse_count(raw: Option<&str>) -> u8 {
    if raw == Some("2") {
        2
    } else {
        1
    }
}

pub fn parse_pair(raw: Option<&str>) -> StagePair {
    let v: serde_json::Value = match serde_json::from_str(raw.unwrap_or("null")) {
        Ok(v) => v,
        Err(_) => return StagePair::default(),
    };
    let s = |k: &str| v.get(k).and_then(serde_json::Value::as_str).filter(|x| !x.is_empty()).map(str::to_string);
    StagePair { left: s("left"), right: s("right") }
}

fn is(a: &Option<String>, b: &str) -> bool {
    a.as_deref() == Some(b)
}

pub fn follow_active(pair: &StagePair, active: Option<&str>) -> StagePair {
    match active.filter(|a| !a.is_empty()) {
        Some(a) if !is(&pair.left, a) && !is(&pair.right, a) => StagePair { left: Some(a.to_string()), right: pair.right.clone() },
        _ => pair.clone(),
    }
}

pub fn open_beside(pair: &StagePair, key: &str, active: Option<&str>) -> StagePair {
    let left = match active.filter(|a| !a.is_empty() && *a != key) {
        Some(a) => Some(a.to_string()),
        None => match pair.left.as_deref().filter(|l| !l.is_empty() && *l != key) {
            Some(l) => Some(l.to_string()),
            None if !is(&pair.right, key) => pair.right.clone(),
            None => None,
        },
    };
    StagePair { left, right: Some(key.to_string()) }
}

pub struct StageInput<'a> {
    pub pair: &'a StagePair,
    pub count: u8,
    pub active: Option<&'a str>,
    pub keys: &'a [String],
    pub single: bool,
    pub recent: Option<&'a dyn Fn(&str) -> f64>,
}

pub fn side_pick(keys: &[String], left: Option<&str>, recent: &dyn Fn(&str) -> f64) -> Option<String> {
    let mut list: Vec<(&String, f64)> = keys.iter().filter(|k| Some(k.as_str()) != left).map(|k| (k, recent(k))).collect();
    list.sort_by(|a, b| {
        let d = b.1 - a.1;
        if d < 0.0 {
            std::cmp::Ordering::Less
        } else if d > 0.0 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    list.first().map(|(k, _)| (*k).clone())
}

pub fn stage_keys(o: &StageInput) -> Vec<String> {
    let ok = |k: Option<&str>| k.filter(|k| !k.is_empty() && o.keys.iter().any(|x| x == k)).map(str::to_string);
    let Some(first) = ok(o.active).or_else(|| ok(o.pair.left.as_deref())).or_else(|| o.keys.first().cloned()).filter(|f| !f.is_empty()) else { return Vec::new() };
    let Some(right) = ok(o.pair.right.as_deref()).filter(|_| o.count == 2 && !o.single) else { return vec![first] };
    let zero = |_: &str| 0.0;
    let left = if first != right {
        Some(first.clone())
    } else {
        match ok(o.pair.left.as_deref()).filter(|l| *l != right) {
            Some(l) => Some(l),
            None => side_pick(o.keys, Some(&right), o.recent.unwrap_or(&zero)),
        }
    };
    match left.filter(|l| !l.is_empty()) {
        Some(l) => vec![l, right],
        None => vec![first],
    }
}

pub fn stage_boxes(keys: &[String]) -> Vec<(String, LBox)> {
    if keys.len() == 2 {
        return vec![(keys[0].clone(), LBox { x: 0.0, y: 0.0, w: 0.5, h: 1.0 }), (keys[1].clone(), LBox { x: 0.5, y: 0.0, w: 0.5, h: 1.0 })];
    }
    keys.iter().take(1).map(|k| (k.clone(), LBox { x: 0.0, y: 0.0, w: 1.0, h: 1.0 })).collect()
}

pub fn seg_of(mode: WsMode, shown: usize) -> StageSeg {
    match mode {
        WsMode::Grid => StageSeg::Grid,
        WsMode::Stage if shown == 2 => StageSeg::Two,
        WsMode::Stage => StageSeg::One,
    }
}
