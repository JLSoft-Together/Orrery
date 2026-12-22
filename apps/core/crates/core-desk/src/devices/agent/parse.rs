use super::input::Input;
use super::selector::Selector;
use serde_json::Value;

pub const TEXT_MAX: usize = 2_000;
pub const CLIP_MAX: usize = 20_000;
pub const BATCH_MAX: usize = 20;
const COORD_MAX: i64 = 20_000;
const LONG_MS: u64 = 800;
const SWIPE_MS: u64 = 300;
const PRESS_MIN_MS: u64 = 300;
const MOVE_MIN_MS: u64 = 20;
const GESTURE_MAX_MS: u64 = 5_000;
const WAIT_MAX_MS: u64 = 5_000;
const KEY_MAX: i64 = 400;
const KEYS: [(&str, i32); 24] = [
    ("home", 3), ("back", 4), ("up", 19), ("down", 20), ("left", 21), ("right", 22), ("center", 23), ("volume_up", 24), ("volume_down", 25), ("tab", 61), ("space", 62), ("enter", 66),
    ("delete", 67), ("menu", 82), ("search", 84), ("play_pause", 85), ("page_up", 92), ("page_down", 93), ("escape", 111), ("forward_delete", 112), ("move_home", 122), ("move_end", 123), ("recents", 187), ("wakeup", 224),
];

#[derive(Clone)]
pub enum Action {
    Do(Input),
    Node { to: Selector, long: Option<u64> },
    Wait(u64),
}

impl Action {
    pub fn kind(&self) -> &'static str {
        match self {
            Action::Do(i) => i.kind(),
            Action::Node { long: None, .. } => "tap_node",
            Action::Node { .. } => "long_press_node",
            Action::Wait(_) => "wait",
        }
    }

    pub fn writes(&self) -> bool {
        !matches!(self, Action::Wait(_))
    }
}

fn coord(v: &Value, key: &str) -> Option<i32> {
    v[key].as_i64().filter(|n| (0..=COORD_MAX).contains(n)).and_then(|n| i32::try_from(n).ok())
}

fn millis(v: &Value, default: u64, lo: u64, hi: u64) -> Option<u64> {
    match &v["ms"] {
        Value::Null => Some(default),
        n => n.as_u64().filter(|n| (lo..=hi).contains(n)),
    }
}

pub fn key_code(v: &Value) -> Option<i32> {
    match v {
        Value::Number(n) => n.as_i64().filter(|n| (1..=KEY_MAX).contains(n)).and_then(|n| i32::try_from(n).ok()),
        Value::String(s) => match s.parse::<i64>() {
            Ok(n) => key_code(&n.into()),
            Err(_) => KEYS.iter().find(|(k, _)| k.eq_ignore_ascii_case(s)).map(|k| k.1),
        },
        _ => None,
    }
}

pub fn text_of(v: &Value, max: usize) -> Option<String> {
    v.as_str().filter(|s| !s.contains('\0') && s.chars().count() <= max).map(str::to_string)
}

pub fn action(v: &Value) -> Option<Action> {
    Some(match v["type"].as_str()? {
        "tap" => Action::Do(Input::Tap { x: coord(v, "x")?, y: coord(v, "y")? }),
        "long_press" => Action::Do(Input::LongPress { x: coord(v, "x")?, y: coord(v, "y")?, ms: millis(v, LONG_MS, PRESS_MIN_MS, GESTURE_MAX_MS)? }),
        "swipe" => Action::Do(Input::Swipe { from: (coord(v, "x")?, coord(v, "y")?), to: (coord(v, "x2")?, coord(v, "y2")?), ms: millis(v, SWIPE_MS, MOVE_MIN_MS, GESTURE_MAX_MS)? }),
        "key" => Action::Do(Input::Key(key_code(&v["key"])?)),
        "text" => Action::Do(Input::Text(text_of(&v["text"], TEXT_MAX).filter(|t| !t.is_empty())?)),
        "tap_node" => Action::Node { to: Selector::parse(&v["node"])?, long: if v["long"] == Value::Bool(true) { Some(millis(v, LONG_MS, PRESS_MIN_MS, GESTURE_MAX_MS)?) } else { None } },
        "wait" => Action::Wait(millis(v, 500, 0, WAIT_MAX_MS)?),
        _ => return None,
    })
}

pub fn actions(v: &Value) -> Option<Vec<Action>> {
    let list = v.as_array().filter(|a| !a.is_empty() && a.len() <= BATCH_MAX)?;
    list.iter().map(action).collect()
}
