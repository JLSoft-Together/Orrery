use serde::{Deserialize, Serialize};

use crate::entities::parse_ms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SessionBucket {
    Needs,
    Running,
    DoneUnseen,
    Recent,
}

pub const BUCKET_ORDER: [SessionBucket; 4] = [SessionBucket::Needs, SessionBucket::Running, SessionBucket::DoneUnseen, SessionBucket::Recent];
pub const NEXT_ROW_HEIGHT: u32 = 52;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NextPrefixMode {
    Commands,
    Sessions,
    Files,
    Projects,
    Prompts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NextScope {
    All,
    Sessions,
    Files,
    Commands,
    Projects,
    Prompts,
}

pub const NEXT_SCOPES: [NextScope; 5] = [NextScope::All, NextScope::Sessions, NextScope::Files, NextScope::Commands, NextScope::Projects];
pub const NEXT_MODES: [NextPrefixMode; 5] = [NextPrefixMode::Sessions, NextPrefixMode::Files, NextPrefixMode::Commands, NextPrefixMode::Projects, NextPrefixMode::Prompts];

fn mode_of(c: char) -> Option<NextPrefixMode> {
    Some(match c {
        '>' => NextPrefixMode::Commands,
        '@' => NextPrefixMode::Sessions,
        '#' => NextPrefixMode::Files,
        ':' => NextPrefixMode::Projects,
        ';' => NextPrefixMode::Prompts,
        _ => return None,
    })
}

pub fn next_prefix_of(mode: NextPrefixMode) -> char {
    match mode {
        NextPrefixMode::Commands => '>',
        NextPrefixMode::Sessions => '@',
        NextPrefixMode::Files => '#',
        NextPrefixMode::Projects => ':',
        NextPrefixMode::Prompts => ';',
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NextPrefix {
    pub mode: Option<NextPrefixMode>,
    pub text: String,
}

pub fn parse_next_prefix(query: &str) -> NextPrefix {
    let q = query.trim_start_matches(crate::js::js_space);
    match q.chars().next().and_then(mode_of) {
        Some(mode) => NextPrefix { mode: Some(mode), text: crate::js::js_trim(&q[1..]).to_string() },
        None => NextPrefix { mode: None, text: crate::js::js_trim(query).to_string() },
    }
}

pub fn scope_of_mode(mode: NextPrefixMode) -> NextScope {
    match mode {
        NextPrefixMode::Commands => NextScope::Commands,
        NextPrefixMode::Sessions => NextScope::Sessions,
        NextPrefixMode::Files => NextScope::Files,
        NextPrefixMode::Projects => NextScope::Projects,
        NextPrefixMode::Prompts => NextScope::Prompts,
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct BucketInput {
    pub status: String,
    pub attention: Option<String>,
    pub needs: Option<bool>,
}

pub fn bucket_of(s: &BucketInput) -> SessionBucket {
    let needs = s.needs.unwrap_or_else(|| matches!(s.status.as_str(), "waiting" | "error") || s.attention.as_deref() == Some("waiting"));
    if needs {
        SessionBucket::Needs
    } else if s.status == "working" {
        SessionBucket::Running
    } else if s.attention.as_deref() == Some("done") {
        SessionBucket::DoneUnseen
    } else {
        SessionBucket::Recent
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rankable {
    pub bucket: SessionBucket,
    #[serde(default)]
    pub since: Option<String>,
}

fn at_of(since: Option<&str>) -> f64 {
    let t = parse_ms(since.unwrap_or(""));
    if t.is_nan() || t == 0.0 { 0.0 } else { t }
}

fn order_of(b: SessionBucket) -> i32 {
    BUCKET_ORDER.iter().position(|x| *x == b).unwrap_or(0) as i32
}

pub fn compare_sessions(a: &Rankable, b: &Rankable) -> f64 {
    let by_bucket = order_of(a.bucket) - order_of(b.bucket);
    if by_bucket != 0 {
        return f64::from(by_bucket);
    }
    let (at, bt) = (at_of(a.since.as_deref()), at_of(b.since.as_deref()));
    if a.bucket == SessionBucket::Needs { at - bt } else { bt - at }
}

pub fn repo_name(cwd: Option<&str>) -> Option<String> {
    let cwd = cwd.filter(|c| !c.is_empty())?;
    cwd.split(['\\', '/']).rfind(|s| !s.is_empty()).map(str::to_string)
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct TermSource {
    pub model: Option<String>,
    pub branch: Option<String>,
    pub cwd: Option<String>,
}

pub fn session_terms(s: &TermSource) -> Vec<String> {
    [s.model.clone(), s.branch.clone(), repo_name(s.cwd.as_deref())].into_iter().flatten().filter(|x| !x.is_empty()).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NextGroup {
    Needs,
    Running,
    DoneUnseen,
    Recent,
    Sessions,
    Projects,
    Favorites,
    Files,
    Nav,
    Actions,
    Prefs,
    Settings,
    Help,
    Prompts,
}

pub const NEXT_GROUP_ORDER: [NextGroup; 14] = [
    NextGroup::Needs,
    NextGroup::Running,
    NextGroup::DoneUnseen,
    NextGroup::Recent,
    NextGroup::Sessions,
    NextGroup::Nav,
    NextGroup::Actions,
    NextGroup::Prefs,
    NextGroup::Help,
    NextGroup::Prompts,
    NextGroup::Projects,
    NextGroup::Favorites,
    NextGroup::Files,
    NextGroup::Settings,
];

pub fn in_next_scope(group: NextGroup, scope: NextScope) -> bool {
    use NextGroup as G;
    match scope {
        NextScope::All => true,
        NextScope::Sessions => matches!(group, G::Needs | G::Running | G::DoneUnseen | G::Recent | G::Sessions),
        NextScope::Projects => matches!(group, G::Projects | G::Favorites),
        NextScope::Files => group == G::Files,
        NextScope::Prompts => group == G::Prompts,
        NextScope::Commands => matches!(group, G::Nav | G::Actions | G::Prefs | G::Help | G::Settings),
    }
}

pub fn group_of_session(bucket: SessionBucket, has_text: bool) -> NextGroup {
    if has_text {
        return NextGroup::Sessions;
    }
    match bucket {
        SessionBucket::Needs => NextGroup::Needs,
        SessionBucket::Running => NextGroup::Running,
        SessionBucket::DoneUnseen => NextGroup::DoneUnseen,
        SessionBucket::Recent => NextGroup::Recent,
    }
}

pub fn cycle_next_scope(current: NextScope, delta: i32) -> NextScope {
    let len = NEXT_SCOPES.len() as i32;
    let idx = NEXT_SCOPES.iter().position(|s| *s == current).map_or(-1, |i| i as i32);
    NEXT_SCOPES[(idx + delta).rem_euclid(len) as usize]
}
