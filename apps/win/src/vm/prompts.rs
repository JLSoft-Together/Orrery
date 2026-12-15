use super::fold::fold;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const PROMPT_FORMAT: &str = "orrery-saved-prompts";
pub const SCOPE_ALL: &str = "all";
pub const MAX_ITEMS: usize = 200;
pub const MAX_TITLE: usize = 80;
pub const MAX_BODY: usize = 4000;
pub const MAX_SCOPE: usize = 4096;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[rustfmt::skip]
pub struct Prompt { pub id: String, pub title: String, pub body: String, pub scope: String, #[serde(rename = "updatedAt", default)] pub updated_at: u64 }

#[derive(Clone, Debug, PartialEq, Eq, Default)]
#[rustfmt::skip]
pub struct Draft { pub title: String, pub body: String, pub scope: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub enum PromptError { Op, Id, Title, Body, Scope, TooMany, NotFound, Io, Unavailable }

#[rustfmt::skip]
const TABLE: [(PromptError, &str); 9] = [
    (PromptError::Op, "invalid-op"), (PromptError::Id, "invalid-id"), (PromptError::Title, "invalid-title"), (PromptError::Body, "invalid-body"), (PromptError::Scope, "invalid-scope"),
    (PromptError::TooMany, "too-many"), (PromptError::NotFound, "not-found"), (PromptError::Io, "io"), (PromptError::Unavailable, "unavailable"),
];

impl PromptError {
    pub fn code(self) -> &'static str {
        TABLE[self as usize].1
    }

    pub fn from_code(code: &str) -> PromptError {
        TABLE.iter().find(|(_, c)| *c == code).map_or(PromptError::Io, |(e, _)| *e)
    }
}

fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn is_absolute(s: &str) -> bool {
    let b = s.as_bytes();
    (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')) || s.starts_with('/') || s.starts_with("\\\\")
}

fn is_control(c: char) -> bool {
    matches!(c, '\u{0}'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{7f}'..='\u{9f}')
}

pub fn has_control_chars(s: &str) -> bool {
    s.chars().any(is_control)
}

pub fn strip_control_chars(s: &str) -> String {
    s.chars().filter(|c| !is_control(*c)).collect()
}

pub fn normalize_body(body: &str) -> String {
    body.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn fits_draft(d: &Draft) -> Option<PromptError> {
    let title = d.title.trim();
    if title.is_empty() || js_len(title) > MAX_TITLE {
        return Some(PromptError::Title);
    }
    if d.body.trim().is_empty() || js_len(&d.body) > MAX_BODY || has_control_chars(&d.body) {
        return Some(PromptError::Body);
    }
    (d.scope != SCOPE_ALL && (js_len(&d.scope) > MAX_SCOPE || !is_absolute(&d.scope))).then_some(PromptError::Scope)
}

fn run_len(t: &[char], from: usize, pred: impl Fn(char) -> bool) -> usize {
    t[from..].iter().take_while(|c| pred(**c)).count()
}

fn word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn known_token(t: &[char], i: usize) -> bool {
    if i > 0 && word(t[i - 1]) {
        return false;
    }
    let starts = |p: &str| p.chars().enumerate().all(|(k, c)| t.get(i + k) == Some(&c));
    let after = |p: &str, pred: fn(char) -> bool| run_len(t, i + p.len(), pred);
    (starts("sk-") && after("sk-", |c| word(c) || c == '-') >= 8)
        || (["ghp_", "gho_", "ghu_", "ghs_", "ghr_"].iter().any(|p| starts(p)) && after("ghp_", |c| c.is_ascii_alphanumeric()) >= 16)
        || (starts("github_pat_") && after("github_pat_", word) >= 16)
        || (starts("AKIA") && after("AKIA", |c| c.is_ascii_digit() || c.is_ascii_uppercase()) >= 16)
        || ((starts("xoxb-") || starts("xoxp-")) && after("xoxb-", |c| c.is_ascii_alphanumeric() || c == '-') >= 8)
}

fn key_value(t: &[char], i: usize) -> bool {
    let lower: String = t[i..t.len().min(i + 12)].iter().collect::<String>().to_ascii_lowercase();
    let Some(len) = ["password", "passwd", "secret", "token", "api_key", "api-key", "apikey"].iter().find(|k| lower.starts_with(**k)).map(|k| k.len()) else { return false };
    let mut j = i + len + run_len(t, i + len, char::is_whitespace);
    if !matches!(t.get(j), Some(':' | '=')) {
        return false;
    }
    j += 1;
    j += run_len(t, j, char::is_whitespace);
    run_len(t, j, |c| !c.is_whitespace()) >= 4
}

fn opaque(body: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '_' | '=');
    let mixed = |r: &str| r.bytes().any(|b| b.is_ascii_digit()) && r.bytes().any(|b| b.is_ascii_lowercase()) && r.bytes().any(|b| b.is_ascii_uppercase());
    body.split(|c| !plain(c)).any(|r| r.len() >= 32) || body.split(|c: char| !(plain(c) || matches!(c, '/' | '.' | '-'))).any(|r| r.len() >= 32 && !r.starts_with('/') && mixed(r))
}

pub fn looks_secret(body: &str) -> bool {
    let t: Vec<char> = body.chars().collect();
    opaque(body) || (0..t.len()).any(|i| known_token(&t, i) || key_value(&t, i))
}

pub fn first_line(text: &str, max: usize) -> String {
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let flat = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > max { format!("{}…", flat.chars().take(max - 1).collect::<String>()) } else { flat }
}

pub fn auto_title(text: &str) -> String {
    first_line(text, 60)
}

pub fn base_name(path: &str) -> String {
    path.split(['/', '\\']).rfind(|p| !p.is_empty()).unwrap_or(path).to_owned()
}

fn norm_path(p: &str) -> String {
    let slashed = p.replace('\\', "/");
    let trimmed = slashed.trim_end_matches('/');
    if trimmed.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && trimmed.as_bytes().get(1) == Some(&b':') { trimmed.to_lowercase() } else { trimmed.to_owned() }
}

pub fn scope_matches(scope: &str, cwd: Option<&str>) -> bool {
    let matches_cwd = |c: &str| {
        let (a, b) = (norm_path(scope), norm_path(c));
        b == a || b.starts_with(&format!("{a}/"))
    };
    scope == SCOPE_ALL || cwd.filter(|c| !c.is_empty()).is_some_and(matches_cwd)
}

pub fn export_text(items: &[Prompt], exported_at: &str) -> String {
    let prompts: Vec<Value> = items.iter().map(|p| json!({"title": p.title, "body": p.body, "scope": p.scope})).collect();
    serde_json::to_string_pretty(&json!({"format": PROMPT_FORMAT, "version": 1, "exportedAt": exported_at, "prompts": prompts})).unwrap_or_default()
}

pub fn parse_import(raw: &Value) -> Option<(Vec<Draft>, usize)> {
    let list = raw.as_array().or_else(|| raw.get("prompts").and_then(Value::as_array).or_else(|| raw.get("items").and_then(Value::as_array)))?;
    let (mut rows, mut skipped) = (Vec::new(), 0);
    for r in list {
        let field = |k: &str| r.get(k).and_then(Value::as_str);
        let row =
            Draft { title: field("title").unwrap_or("").trim().to_owned(), body: normalize_body(field("body").unwrap_or("")), scope: field("scope").unwrap_or(SCOPE_ALL).to_owned() };
        if fits_draft(&row).is_some() || rows.len() >= MAX_ITEMS {
            skipped += 1;
        } else {
            rows.push(row);
        }
    }
    Some((rows, skipped))
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
#[rustfmt::skip]
pub struct VarContext { pub branch: Option<String>, pub project: Option<String>, pub cwd: Option<String> }

const VARS: [&str; 3] = ["branch", "project", "cwd"];

impl VarContext {
    #[rustfmt::skip]
    fn get(&self, name: &str) -> Option<&str> { match name { "branch" => &self.branch, "project" => &self.project, _ => &self.cwd }.as_deref().filter(|v| !v.is_empty()) }
}

fn var_at(s: &str) -> Option<&'static str> {
    VARS.iter().copied().find(|v| s.strip_prefix('{').and_then(|r| r.strip_prefix(*v)).is_some_and(|r| r.starts_with('}')))
}

pub fn used_vars(body: &str) -> Vec<&'static str> {
    body.match_indices('{').filter_map(|(i, _)| var_at(&body[i..])).fold(Vec::new(), |mut out, v| {
        if !out.contains(&v) {
            out.push(v);
        }
        out
    })
}

pub fn expand_vars(body: &str, ctx: &VarContext) -> (String, Vec<String>) {
    let (mut text, mut missing, mut rest) = (String::with_capacity(body.len()), Vec::<String>::new(), body);
    while let Some(at) = rest.find('{') {
        text.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(name) = var_at(rest) else {
            text.push('{');
            rest = &rest[1..];
            continue;
        };
        let whole = &rest[..name.len() + 2];
        rest = &rest[name.len() + 2..];
        match ctx.get(name) {
            Some(v) => text.push_str(v),
            None if missing.iter().any(|m| m == name) => text.push_str(whole),
            None => {
                text.push_str(whole);
                missing.push(name.to_owned());
            }
        }
    }
    text.push_str(rest);
    (text, missing)
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
#[rustfmt::skip]
pub struct InsertTarget { pub agent: bool, pub live: bool, pub prefill: Option<String>, pub compact: bool, pub status: Option<String> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub enum InsertBlock { NoPane, NotAgent, Busy, Waiting }

#[derive(Clone, Debug, PartialEq, Eq)]
#[rustfmt::skip]
pub enum InsertPlan { Ready { prefill: String, missing: Vec<String> }, Blocked(InsertBlock) }

pub fn plan_insert(target: Option<&InsertTarget>, body: &str, ctx: &VarContext) -> InsertPlan {
    use InsertBlock::*;
    let blocked = match target.filter(|t| t.live) {
        None => Some(NoPane),
        Some(t) if !t.agent => Some(NotAgent),
        Some(t) if t.prefill.as_deref().is_some_and(|p| !p.is_empty()) || t.compact => Some(Busy),
        Some(t) => match t.status.as_deref() {
            Some("waiting") => Some(Waiting),
            Some(s) if !matches!(s, "idle" | "working" | "") => Some(Busy),
            _ => None,
        },
    };
    if let Some(b) = blocked {
        return InsertPlan::Blocked(b);
    }
    let (prefill, missing) = expand_vars(body, ctx);
    InsertPlan::Ready { prefill, missing }
}

#[derive(Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub struct PaletteRow { pub prompt: Prompt, pub hint: String, pub local: bool }

pub fn palette_rows(items: &[Prompt], text: &str, cwd: Option<&str>) -> Vec<PaletteRow> {
    let folded = fold(text);
    let words: Vec<&str> = folded.split_whitespace().collect();
    let mut rows: Vec<(u8, usize, PaletteRow)> = Vec::new();
    for (at, p) in items.iter().enumerate() {
        let (title, body) = (fold(&p.title), fold(&p.body));
        if !words.iter().all(|w| title.contains(w) || body.contains(w)) {
            continue;
        }
        let in_title = words.iter().all(|w| title.contains(w));
        let all = p.scope == SCOPE_ALL;
        let local = !all && scope_matches(&p.scope, cwd);
        let hint = if all { first_line(&p.body, 90) } else { format!("{}: {}", base_name(&p.scope), first_line(&p.body, 70)) };
        let rank = u8::from(!local) + u8::from(!local && !all);
        let score = if in_title { rank } else { rank + 4 };
        rows.push((score, at, PaletteRow { prompt: p.clone(), hint, local }));
    }
    rows.sort_by_key(|(score, at, _)| (*score, *at));
    rows.into_iter().map(|(_, _, r)| r).collect()
}

#[rustfmt::skip]
fn item_json(id: Option<&str>, d: &Draft) -> Value {
    let mut item = json!({"title": d.title, "body": d.body, "scope": d.scope});
    if let Some(id) = id { item["id"] = json!(id); }
    item
}

#[rustfmt::skip]
pub fn set_add(draft: &Draft) -> Value { json!({"op": "upsert", "item": item_json(None, draft)}) }

#[rustfmt::skip]
pub fn set_update(id: &str, draft: &Draft) -> Value { json!({"op": "upsert", "item": item_json(Some(id), draft)}) }

#[rustfmt::skip]
pub fn set_delete(id: &str) -> Value { json!({"op": "delete", "id": id}) }

pub fn parse_list(reply: &Value) -> Vec<Prompt> {
    reply.get("items").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect()).unwrap_or_default()
}

pub fn parse_error(reply: &Value) -> Option<PromptError> {
    (reply.get("ok") != Some(&Value::Bool(true))).then(|| PromptError::from_code(reply.get("error").and_then(Value::as_str).unwrap_or("")))
}

#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;

    fn d(title: &str, body: &str, scope: &str) -> Draft { Draft { title: title.into(), body: body.into(), scope: scope.into() } }
    fn p(id: &str, title: &str, body: &str, scope: &str) -> Prompt { Prompt { id: id.into(), title: title.into(), body: body.into(), scope: scope.into(), updated_at: 1 } }
    fn ctx(b: Option<&str>, pr: Option<&str>, c: Option<&str>) -> VarContext { VarContext { branch: b.map(Into::into), project: pr.map(Into::into), cwd: c.map(Into::into) } }

    #[test]
    fn draft_limits_and_controls() {
        let fits = |t: &str, b: &str, s: &str| fits_draft(&d(t, b, s));
        assert_eq!(fits(&"t".repeat(MAX_TITLE), &"b".repeat(MAX_BODY), "all"), None);
        assert_eq!((fits(&"t".repeat(81), "b", "all"), fits("t", &"b".repeat(4001), "all")), (Some(PromptError::Title), Some(PromptError::Body)));
        assert_eq!((fits("  ", "b", "all"), fits("t", " \n ", "all"), fits("t", "b", "relative/dir")), (Some(PromptError::Title), Some(PromptError::Body), Some(PromptError::Scope)));
        assert_eq!((fits("t", "b", "D:\\work\\app"), fits("t", "b", "/home/me/app"), fits("t", "a\tb\nc", "all")), (None, None, None));
        for bad in ["a\u{1b}[31mb", "a\u{3}b", "x\u{1b}[201~y", "a\u{7f}b", "a\u{85}b", "a\u{0}b"] {
            assert!(has_control_chars(bad) && fits("t", bad, "all") == Some(PromptError::Body));
        }
        assert!(!has_control_chars("a\tb\nc\r\nd"));
        assert_eq!(strip_control_chars("/clear\u{1b}[201~\u{3} now\nline\ttab"), "/clear[201~ now\nline\ttab");
        assert_eq!(normalize_body("a\r\nb\rc\nd"), "a\nb\nc\nd");
        assert_eq!((PromptError::Scope.code(), PromptError::from_code("too-many"), PromptError::from_code("weird")), ("invalid-scope", PromptError::TooMany, PromptError::Io));
    }

    #[test]
    fn text_secrets_scopes() {
        assert_eq!(auto_title("\n\n  fix   the   build \nmore"), "fix the build");
        let cut = auto_title(&"x".repeat(100));
        assert_eq!((cut.chars().count(), cut.ends_with('…')), (60, true));
        assert_eq!((base_name("D:\\work\\app\\"), base_name("/home/me/app")), ("app".into(), "app".into()));
        assert_eq!((first_line("\n  a   b  \nc", 90), first_line(&"x".repeat(200), 10).chars().count()), ("a b".into(), 10));
        assert!(["use sk-abcdefghijkl1234 to call", "password: hunter22", "key AKIAQ3EGRTWYZ7KJ2M4N here", "blob Zq81kLmn02pXZq81kLmn02pXZq81kLmn02pXabc"].iter().all(|t| looks_secret(t)));
        assert!(["Review the diff in C:\\Users\\me\\app and summarize", "Fix {branch} in {project}\nthen run the tests", "password: ab"].iter().all(|t| !looks_secret(t)));
        assert!(scope_matches("all", None) && scope_matches("D:\\work\\app", Some("d:/work/app/")) && scope_matches("D:\\work\\app", Some("D:\\work\\app\\src")));
        assert!(!scope_matches("D:\\work\\app", Some("D:\\work\\app2")) && !scope_matches("/home/me/app", Some("/home/me/App")) && !scope_matches("D:\\work\\app", None));
    }

    #[test]
    fn export_import() {
        let out: Value = serde_json::from_str(&export_text(&[p("a", "One", "line1\nline2", "all")], "1970-01-01T00:00:00.000Z")).unwrap();
        assert_eq!((out["format"].as_str(), &out["prompts"]), (Some("orrery-saved-prompts"), &json!([{"title": "One", "body": "line1\nline2", "scope": "all"}])));
        assert_eq!(parse_import(&out), Some((vec![d("One", "line1\nline2", "all")], 0)));
        let bad = json!({"items": [{"title": "ok", "body": "x"}, {"title": "", "body": "x"}, "junk", {"title": "bad", "body": "x", "scope": "nowhere"}]});
        assert_eq!(parse_import(&bad), Some((vec![d("ok", "x", "all")], 3)));
        assert_eq!(parse_import(&json!([{"title": "a", "body": "x\u{1b}[201~y"}, {"title": "b", "body": "ok"}])).map(|r| r.1), Some(1));
        assert_eq!((parse_import(&Value::Null), parse_import(&json!({"prompts": "no"})), parse_import(&json!("text"))), (None, None, None));
    }

    #[test]
    fn vars() {
        let full = ctx(Some("feat/x"), Some("app"), Some("D:\\work\\app"));
        assert_eq!(expand_vars("On {branch} of {project} in {cwd}: go", &full), ("On feat/x of app in D:\\work\\app: go".into(), vec![]));
        assert_eq!(expand_vars("{branch} {branch} {project}", &ctx(None, Some("app"), None)), ("{branch} {branch} app".into(), vec!["branch".to_owned()]));
        assert_eq!(expand_vars("{file} {x} ${branch} {", &ctx(Some("{cwd}"), None, Some("C"))), ("{file} {x} ${cwd} {".into(), vec![]));
        assert_eq!(expand_vars("{branch}", &ctx(Some("a$&b$'"), None, None)).0, "a$&b$'");
        assert_eq!(used_vars("{cwd} {branch} {cwd}"), ["cwd", "branch"]);
    }

    #[test]
    fn insert_plans() {
        let agent = InsertTarget { agent: true, live: true, ..Default::default() };
        let c = ctx(Some("main"), Some("app"), None);
        let with = |t: InsertTarget| plan_insert(Some(&t), "p", &c);
        let block = |b: InsertBlock| InsertPlan::Blocked(b);
        assert_eq!(plan_insert(Some(&agent), "Review {branch}", &c), InsertPlan::Ready { prefill: "Review main".into(), missing: vec![] });
        assert_eq!(plan_insert(Some(&agent), "a\n\n  b\nc", &c), InsertPlan::Ready { prefill: "a\n\n  b\nc".into(), missing: vec![] });
        assert_eq!((with(InsertTarget { prefill: Some("x".into()), ..agent.clone() }), with(InsertTarget { compact: true, ..agent.clone() })), (block(InsertBlock::Busy), block(InsertBlock::Busy)));
        assert_eq!((plan_insert(None, "p", &c), with(InsertTarget { live: false, ..agent.clone() })), (block(InsertBlock::NoPane), block(InsertBlock::NoPane)));
        assert_eq!(with(InsertTarget { agent: false, ..agent.clone() }), block(InsertBlock::NotAgent));
        let status = |s: &str| with(InsertTarget { status: Some(s.into()), ..agent.clone() });
        assert_eq!((status("waiting"), status("error"), status("unknown")), (block(InsertBlock::Waiting), block(InsertBlock::Busy), block(InsertBlock::Busy)));
        assert!(matches!(status("idle"), InsertPlan::Ready { .. }) && matches!(status("working"), InsertPlan::Ready { .. }));
        assert!(matches!(plan_insert(Some(&agent), "On {branch} {project}", &ctx(None, Some("app"), None)), InsertPlan::Ready { prefill, missing } if prefill == "On {branch} app" && missing == ["branch"]));
    }

    #[test]
    fn palette() {
        let items = [
            p("a", "Review diff", "Review the diff of {branch}", "all"), p("b", "Fix build", "Run the build and fix errors", "D:\\work\\app"),
            p("c", "Other repo", "Fix the lint", "D:\\work\\other"), p("d", "Giải thích lỗi", "Explain the error", "all"),
        ];
        let ids = |rows: Vec<PaletteRow>| rows.into_iter().map(|r| r.prompt.id).collect::<Vec<_>>();
        let rows = palette_rows(&items, "", Some("D:\\work\\app\\src"));
        assert!(rows[0].local);
        assert_eq!(ids(rows), ["b", "a", "d", "c"]);
        assert_eq!((ids(palette_rows(&items, "giai thich", None)), ids(palette_rows(&items, "lint fix", None))), (vec!["d".to_owned()], vec!["c".to_owned()]));
        assert!(palette_rows(&items, "nothing here", None).is_empty());
        assert_eq!(ids(palette_rows(&[p("x", "Plain", "fix it", "all"), p("y", "Fix it", "other", "all")], "fix", None)), ["y", "x"]);
        assert!(palette_rows(&items, "build", Some("D:\\work\\app"))[0].hint.starts_with("app: "));
    }

    #[test]
    fn wire_shapes() {
        let draft = d("T", "B", "all");
        assert_eq!(set_add(&draft), json!({"op": "upsert", "item": {"title": "T", "body": "B", "scope": "all"}}));
        assert_eq!(set_update("id-1", &draft), json!({"op": "upsert", "item": {"id": "id-1", "title": "T", "body": "B", "scope": "all"}}));
        assert_eq!(set_delete("id-1"), json!({"op": "delete", "id": "id-1"}));
        let reply = json!({"ok": true, "version": 1, "recovered": false, "items": [{"id": "a", "title": "T", "body": "B", "scope": "all", "updatedAt": 5}, {"id": 3}]});
        assert_eq!(parse_list(&reply), vec![Prompt { id: "a".into(), title: "T".into(), body: "B".into(), scope: "all".into(), updated_at: 5 }]);
        assert_eq!((parse_error(&reply), parse_error(&json!({"ok": false, "error": "too-many"})).filter(|_| parse_list(&json!({"ok": false})).is_empty())), (None, Some(PromptError::TooMany)));
    }
}
