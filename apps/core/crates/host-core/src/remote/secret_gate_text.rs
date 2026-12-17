use serde_json::{json, Map, Value};

use core_desk::preview::secrets::hide;

use super::super::push_content::clean;

const SHOWN: usize = 3;
const PATH_MAX: usize = 48;
const TARGET_MAX: usize = 80;
const DETAIL_MAX: usize = 180;

fn kind(vi: bool, raw: &str) -> &'static str {
    match (raw, vi) {
        ("github", false) => "GitHub token",
        ("github", true) => "Token GitHub",
        ("aws", false) => "AWS access key",
        ("aws", true) => "Access key AWS",
        ("openai", _) => "API key (sk-)",
        ("slack", false) => "Slack token",
        ("slack", true) => "Token Slack",
        ("cloudflare", false) => "Cloudflare token",
        ("cloudflare", true) => "Token Cloudflare",
        ("private-key", _) => "Private key",
        ("env", false) => ".env value",
        ("env", true) => "Giá trị .env",
        ("allow-list", false) => "Turns off secret checks",
        ("allow-list", true) => "Tắt bớt kiểm secret",
        ("assignment", false) => "Hard-coded secret",
        ("assignment", true) => "Secret viết cứng",
        _ => "Secret",
    }
}

fn tail(path: &str) -> String {
    let safe = clean(path, &hide, usize::MAX);
    let n = safe.chars().count();
    if n <= PATH_MAX {
        return safe;
    }
    format!("…{}", safe.chars().skip(n - PATH_MAX + 1).collect::<String>())
}

fn place(vi: bool, push: bool, req: &Map<String, Value>) -> String {
    if !push {
        return if vi { "Trong phần đã stage" } else { "In the staged changes" }.to_owned();
    }
    let field = |k: &str| req.get(k).and_then(Value::as_str).unwrap_or("");
    let source = field("ref").trim_start_matches("refs/heads/");
    clean(&format!("{source} → {}/{}", field("remote"), field("branch")), &hide, TARGET_MAX)
}

fn cancel(vi: bool) -> &'static str {
    if vi {
        "Huỷ"
    } else {
        "Cancel"
    }
}

pub fn changed(vi: bool, push: bool, req: &Map<String, Value>) -> Value {
    let (title, note, ok) = match (push, vi) {
        (true, false) => ("The branch or remote has changed", "Nothing was pushed. Check the newest commits for secrets, then push them?", "Check and push"),
        (true, true) => ("Nhánh hoặc remote vừa thay đổi", "Chưa push gì. Kiểm secret các commit mới nhất rồi push?", "Kiểm rồi push"),
        (false, false) => ("The staged files changed", "Nothing was committed. Check them for secrets again, then commit?", "Check and commit"),
        (false, true) => ("Phần đã stage vừa thay đổi", "Chưa commit gì. Kiểm secret lại rồi commit?", "Kiểm rồi commit"),
    };
    json!({ "title": title, "detail": format!("{}\n{note}", place(vi, push, req)), "ok": ok, "cancel": cancel(vi) })
}

fn scan_gap(vi: bool, push: bool, block: &Value) -> String {
    let scanned = block["scanned"].as_u64().filter(|_| push);
    match (block["scanError"].as_str(), scanned, vi) {
        (Some("partial"), Some(n), false) => format!("Only the newest {n} commits were checked."),
        (Some("partial"), Some(n), true) => format!("Chỉ kiểm được {n} commit mới nhất."),
        (Some("partial"), None, false) => "Only part of the changes could be checked.".to_owned(),
        (Some("partial"), None, true) => "Chỉ kiểm được một phần thay đổi.".to_owned(),
        (Some("timeout"), _, false) => "The check took too long.".to_owned(),
        (Some("timeout"), _, true) => "Kiểm quá lâu nên đã dừng.".to_owned(),
        (_, _, false) => "The check failed.".to_owned(),
        (_, _, true) => "Không kiểm được.".to_owned(),
    }
}

pub fn blocked(vi: bool, push: bool, req: &Map<String, Value>, block: &Value) -> Value {
    let hits = block["hits"].as_array().map_or(&[][..], Vec::as_slice);
    let mut lines = vec![place(vi, push, req)];
    let title = if hits.is_empty() {
        lines.push(scan_gap(vi, push, block));
        lines.push(if vi { "Chỉ tiếp tục khi chắc chắn không có secret." } else { "Continue only if you are sure there are no secrets." }.to_owned());
        if vi { "Chưa kiểm xong secret" } else { "Secret check did not finish" }.to_owned()
    } else {
        for h in hits.iter().take(SHOWN) {
            lines.push(format!("{}:{} ({})", tail(h["path"].as_str().unwrap_or("")), h["line"].as_u64().unwrap_or(0), kind(vi, h["kind"].as_str().unwrap_or(""))));
        }
        let more = hits.len().saturating_sub(SHOWN);
        if more > 0 {
            lines.push(if vi { format!("và {more} chỗ khác") } else { format!("and {more} more") });
        }
        if block["truncated"] == true {
            lines.push(if vi { "Chỉ kiểm được một phần." } else { "Only part could be checked." }.to_owned());
        }
        match (vi, hits.len()) {
            (true, n) => format!("Có thể có {n} secret"),
            (false, 1) => "1 possible secret".to_owned(),
            (false, n) => format!("{n} possible secrets"),
        }
    };
    let ok = match (push, vi) {
        (true, false) => "Push anyway",
        (true, true) => "Vẫn push",
        (false, false) => "Commit anyway",
        (false, true) => "Vẫn commit",
    };
    json!({ "title": title, "detail": lines.join("\n"), "ok": ok, "cancel": cancel(vi) })
}

fn reason(vi: bool, code: &str) -> &'static str {
    match (code, vi) {
        ("non-ff", false) => "the remote has newer commits",
        ("non-ff", true) => "remote có commit mới hơn",
        ("auth", false) => "sign-in to the remote failed",
        ("auth", true) => "đăng nhập remote không được",
        ("remote-rejected", false) => "the remote refused it",
        ("remote-rejected", true) => "remote từ chối",
        ("no-remote", false) => "the repo has no remote",
        ("no-remote", true) => "repo chưa có remote",
        ("timeout", false) => "it took too long",
        ("timeout", true) => "chạy quá lâu",
        ("hook", false) => "a git hook stopped it",
        ("hook", true) => "git hook chặn lại",
        ("nothing", false) => "nothing is staged",
        ("nothing", true) => "chưa stage gì",
        ("pushed", false) => "the last commit is already pushed",
        ("pushed", true) => "commit cuối đã push rồi",
        ("invalid", false) => "the remote or branch is not valid",
        ("invalid", true) => "remote hoặc nhánh không hợp lệ",
        (_, false) => "git reported an error",
        (_, true) => "git báo lỗi",
    }
}

pub fn unfinished(vi: bool, push: bool, req: &Map<String, Value>, code: &str, detail: &str) -> Value {
    let what = if push { "Push" } else { "Commit" };
    let title = if vi { format!("{what} chưa xong: {}", reason(vi, code)) } else { format!("{what} did not finish: {}", reason(vi, code)) };
    let mut lines = vec![place(vi, push, req)];
    let more = clean(detail, &hide, DETAIL_MAX);
    if !more.is_empty() {
        lines.push(more);
    }
    let (ok, cancel) = if vi { ("Thử lại", "Đóng") } else { ("Try again", "Close") };
    json!({ "title": title, "detail": lines.join("\n"), "ok": ok, "cancel": cancel })
}
