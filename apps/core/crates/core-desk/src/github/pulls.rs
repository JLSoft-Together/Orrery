use super::api::{self, encode_component, encode_path, Method};
use super::err::{self, GhErr};
use serde_json::{json, Value};
use std::time::Duration;

pub const TIMEOUT: Duration = Duration::from_secs(15);
const BRANCHES_MAX: usize = 300;
const TITLE_MAX: usize = 256;
const BODY_MAX: usize = 60_000;

pub struct RepoRef<'a> {
    pub base: &'a str,
    pub token: &'a str,
    pub owner: &'a str,
    pub repo: &'a str,
}

impl RepoRef<'_> {
    pub fn valid(&self) -> bool {
        api::name_ok(self.owner) && api::name_ok(self.repo)
    }

    pub fn route(&self, rest: &str) -> String {
        format!("/repos/{}/{}{rest}", encode_component(self.owner), encode_component(self.repo))
    }

    fn get(&self, rest: &str, need: &str) -> Result<Value, GhErr> {
        if !self.valid() {
            return Err(GhErr::new("invalid"));
        }
        let res = api::fetch(self.base, self.token, &self.route(rest), TIMEOUT)?;
        Ok(err::ok_or(res, self.token, need)?.body)
    }

    fn send(&self, method: Method, rest: &str, body: Option<&Value>, need: &str) -> Result<Value, GhErr> {
        if !self.valid() {
            return Err(GhErr::new("invalid"));
        }
        let res = api::send(method, self.base, self.token, &self.route(rest), body, TIMEOUT)?;
        Ok(err::ok_or(res, self.token, need)?.body)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeMethod {
    Merge,
    Squash,
    Rebase,
}

impl MergeMethod {
    pub fn parse(v: &str) -> Option<Self> {
        match v {
            "merge" => Some(MergeMethod::Merge),
            "squash" => Some(MergeMethod::Squash),
            "rebase" => Some(MergeMethod::Rebase),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            MergeMethod::Merge => "merge",
            MergeMethod::Squash => "squash",
            MergeMethod::Rebase => "rebase",
        }
    }
}

fn bad_char(c: char) -> bool {
    c.is_control() || c.is_whitespace() || matches!(c, '~' | '^' | ':' | '?' | '*' | '[' | '\\') || is_format_char(c)
}

fn is_format_char(c: char) -> bool {
    matches!(c as u32,
        0x00AD | 0x0600..=0x0605 | 0x061C | 0x06DD | 0x070F | 0x0890..=0x0891 | 0x08E2 | 0x180E
        | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0x2066..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB
        | 0x110BD | 0x110CD | 0x13430..=0x1343F | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A | 0xE0001 | 0xE0020..=0xE007F)
}

pub fn branch_ok(b: &str) -> bool {
    if b.is_empty() || b.len() > 255 || b == "@" || b.starts_with('/') || b.ends_with('/') || b.ends_with('.') || b.contains("..") || b.contains("@{") || b.chars().any(bad_char) {
        return false;
    }
    b.split('/').all(|seg| !seg.is_empty() && !seg.starts_with('.') && !seg.starts_with('-') && !seg.ends_with(".lock"))
}

pub fn sha_ok(s: &str) -> bool {
    (7..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn pr_view(p: &Value) -> Value {
    let s = |k: &str| p.get(k).cloned().unwrap_or(Value::Null);
    let merged = p.get("merged").and_then(Value::as_bool).unwrap_or(false) || p.get("merged_at").is_some_and(|m| !m.is_null());
    let state = if merged { "merged" } else { p.get("state").and_then(Value::as_str).unwrap_or("open") };
    json!({
        "number": s("number"),
        "title": s("title"),
        "url": s("html_url"),
        "state": state,
        "draft": p.get("draft").and_then(Value::as_bool).unwrap_or(false),
        "head": p.pointer("/head/ref").cloned().unwrap_or(Value::Null),
        "headSha": p.pointer("/head/sha").cloned().unwrap_or(Value::Null),
        "base": p.pointer("/base/ref").cloned().unwrap_or(Value::Null),
        "mergeable": s("mergeable"),
        "mergeableState": s("mergeable_state"),
    })
}

pub fn find_pr(r: &RepoRef, head: &str) -> Result<Option<Value>, GhErr> {
    if !branch_ok(head) {
        return Err(GhErr::new("invalid"));
    }
    let q = format!("/pulls?state=open&per_page=5&head={}", encode_component(&format!("{}:{head}", r.owner)));
    let list = r.get(&q, "Pull requests (read)")?;
    let Some(first) = list.as_array().and_then(|a| a.first()) else { return Ok(None) };
    let number = first.get("number").and_then(Value::as_u64).unwrap_or(0);
    if number == 0 {
        return Ok(Some(pr_view(first)));
    }
    match r.get(&format!("/pulls/{number}"), "Pull requests (read)") {
        Ok(full) => Ok(Some(pr_view(&full))),
        Err(_) => Ok(Some(pr_view(first))),
    }
}

pub fn find_closed_pr(r: &RepoRef, head: &str) -> Result<Option<Value>, GhErr> {
    if !branch_ok(head) {
        return Err(GhErr::new("invalid"));
    }
    let q = format!("/pulls?state=closed&sort=updated&direction=desc&per_page=1&head={}", encode_component(&format!("{}:{head}", r.owner)));
    let list = r.get(&q, "Pull requests (read)")?;
    let Some(first) = list.as_array().and_then(|a| a.first()) else { return Ok(None) };
    let number = first.get("number").and_then(Value::as_u64).unwrap_or(0);
    if number == 0 {
        return Ok(Some(pr_view(first)));
    }
    match r.get(&format!("/pulls/{number}"), "Pull requests (read)") {
        Ok(full) => Ok(Some(pr_view(&full))),
        Err(_) => Ok(Some(pr_view(first))),
    }
}

pub fn create_ok(base: &str, head: &str, title: &str) -> bool {
    branch_ok(base) && branch_ok(head) && base != head && !title.trim().is_empty()
}

pub fn deletable_head(r: &RepoRef, branch: &str) -> Result<(), GhErr> {
    if !branch_ok(branch) || branch == default_branch(r)? {
        return Err(GhErr::new("invalid"));
    }
    if find_pr(r, branch)?.is_some() {
        return Err(GhErr::new("gh.notMergeable"));
    }
    let Some(closed) = find_closed_pr(r, branch)? else { return Err(GhErr::new("gh.notFound")) };
    let number = closed.get("number").and_then(Value::as_u64).unwrap_or(0);
    let facts = pr_facts(r, number)?;
    if facts.open || facts.head != branch {
        return Err(GhErr::new("gh.notMergeable"));
    }
    if !facts.same_repo() {
        return Err(GhErr::new("gh.forkHead"));
    }
    Ok(())
}

pub fn create_pr(r: &RepoRef, base: &str, head: &str, title: &str, body: &str) -> Result<Value, GhErr> {
    let title = title.trim();
    if !create_ok(base, head, title) {
        return Err(GhErr::new("invalid"));
    }
    let payload = json!({
        "title": crate::js::slice(title, TITLE_MAX),
        "head": head,
        "base": base,
        "body": crate::js::slice(body, BODY_MAX),
        "draft": false,
    });
    let out = r.send(Method::Post, "/pulls", Some(&payload), "Pull requests (write)")?;
    Ok(pr_view(&out))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrFacts {
    pub head: String,
    pub base: String,
    pub head_repo: String,
    pub base_repo: String,
    pub open: bool,
    pub head_sha: String,
}

impl PrFacts {
    pub fn from_value(p: &Value) -> Option<Self> {
        let t = |ptr: &str| p.pointer(ptr).and_then(Value::as_str).unwrap_or("").to_string();
        let f = PrFacts {
            head: t("/head/ref"),
            base: t("/base/ref"),
            head_repo: t("/head/repo/full_name"),
            base_repo: t("/base/repo/full_name"),
            open: t("/state") == "open",
            head_sha: t("/head/sha"),
        };
        (branch_ok(&f.head) && branch_ok(&f.base)).then_some(f)
    }

    pub fn same_repo(&self) -> bool {
        !self.head_repo.is_empty() && self.head_repo.eq_ignore_ascii_case(&self.base_repo)
    }

    pub fn may_delete_head(&self, merged: bool) -> bool {
        merged && self.same_repo() && branch_ok(&self.head)
    }
}

pub fn pr_facts(r: &RepoRef, number: u64) -> Result<PrFacts, GhErr> {
    if number == 0 {
        return Err(GhErr::new("invalid"));
    }
    let v = r.get(&format!("/pulls/{number}"), "Pull requests (read)")?;
    PrFacts::from_value(&v).ok_or_else(|| GhErr::new("gh.http"))
}

pub fn merge_pr(r: &RepoRef, number: u64, method: MergeMethod, sha: &str) -> Result<Value, GhErr> {
    if number == 0 || !sha_ok(sha) {
        return Err(GhErr::new("invalid"));
    }
    let payload = json!({"merge_method": method.as_str(), "sha": sha});
    let out = r.send(Method::Put, &format!("/pulls/{number}/merge"), Some(&payload), "Contents (write)")?;
    Ok(json!({"merged": out.get("merged").and_then(Value::as_bool).unwrap_or(false), "sha": out.get("sha").cloned().unwrap_or(Value::Null)}))
}

pub fn delete_branch(r: &RepoRef, branch: &str) -> Result<(), GhErr> {
    if !branch_ok(branch) {
        return Err(GhErr::new("invalid"));
    }
    match r.send(Method::Delete, &format!("/git/refs/heads/{}", encode_path(branch)), None, "Contents (write)") {
        Ok(_) => Ok(()),
        Err(e) if e.code == "gh.invalid" && e.detail.as_deref().is_some_and(|d| d.contains("Reference does not exist")) => Ok(()),
        Err(e) => Err(e),
    }
}

pub fn default_branch(r: &RepoRef) -> Result<String, GhErr> {
    let repo = r.get("", "Metadata (read)")?;
    repo.get("default_branch").and_then(Value::as_str).filter(|b| !b.is_empty()).map(str::to_string).ok_or_else(|| GhErr::new("gh.http"))
}

pub fn remote_branches(r: &RepoRef) -> Result<Vec<String>, GhErr> {
    let mut out = Vec::new();
    for page in 1..=3 {
        let list = r.get(&format!("/branches?per_page=100&page={page}"), "Contents (read)")?;
        let Some(items) = list.as_array() else { break };
        out.extend(items.iter().filter_map(|b| b.get("name").and_then(Value::as_str)).map(str::to_string));
        if items.len() < 100 || out.len() >= BRANCHES_MAX {
            break;
        }
    }
    out.truncate(BRANCHES_MAX);
    Ok(out)
}
