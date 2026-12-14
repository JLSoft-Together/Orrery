use serde_json::{json, Map, Value};

pub const ITEMS_MAX: usize = 300;
pub const TEXT_MAX: usize = 300;
pub const LINE_MAX: usize = 200;
pub const TAGS: [&str; 2] = ["ads", "iap"];
pub const MARKS: [&str; 3] = ["pass", "fail", "skip"];

fn clean(s: &str, max: usize) -> String {
    let t: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    t.chars().take(max).collect()
}

fn slug(s: &str) -> String {
    let out: String = s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let out = out.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if out.is_empty() { "screen".into() } else { out.chars().take(32).collect() }
}

fn item(id: String, screen: &str, step: &str, expect: &str, tag: Option<&str>) -> Option<Value> {
    let (screen, step, expect) = (clean(screen, TEXT_MAX), clean(step, TEXT_MAX), clean(expect, TEXT_MAX));
    if screen.is_empty() || step.is_empty() {
        return None;
    }
    Some(json!({"id": clean(&id, 64), "screen": screen, "step": step, "expect": expect, "tag": tag.filter(|t| TAGS.contains(t))}))
}

fn unique(items: Vec<Value>) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for mut it in items {
        let base = it["id"].as_str().unwrap_or("").to_string();
        let mut id = if base.is_empty() { "item".to_string() } else { base.clone() };
        let mut n = 2;
        while !seen.insert(id.clone()) {
            id = format!("{base}-{n}");
            n += 1;
        }
        it["id"] = json!(id);
        out.push(it);
        if out.len() >= ITEMS_MAX {
            break;
        }
    }
    out
}

pub fn parse_json(text: &str) -> Option<Vec<Value>> {
    let v: Value = serde_json::from_str(text).ok()?;
    let list = v.get("items").and_then(Value::as_array).or_else(|| v.as_array())?;
    let mut counts: Map<String, Value> = Map::new();
    let items = list
        .iter()
        .filter_map(|r| {
            let screen = r["screen"].as_str().unwrap_or("");
            let n = counts.get(screen).and_then(Value::as_u64).unwrap_or(0) + 1;
            counts.insert(screen.to_string(), json!(n));
            let id = r["id"].as_str().map(String::from).unwrap_or_else(|| format!("{}-{n}", slug(screen)));
            item(id, screen, r["step"].as_str().unwrap_or(""), r["expect"].as_str().unwrap_or(""), r["tag"].as_str())
        })
        .collect();
    Some(unique(items))
}

pub fn parse_md(text: &str) -> Vec<Value> {
    let mut screen = String::new();
    let mut n = 0;
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if let Some(h) = line.strip_prefix("## ").or_else(|| line.strip_prefix("### ")) {
            screen = h.trim().to_string();
            n = 0;
            continue;
        }
        let Some(body) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) else { continue };
        let body = body.trim_start_matches("[ ]").trim_start_matches("[x]").trim_start_matches("[X]").trim();
        let (tag, body) = match body.strip_prefix('[').and_then(|b| b.split_once(']')) {
            Some((t, rest)) if TAGS.contains(&t.trim().to_lowercase().as_str()) => (Some(t.trim().to_lowercase()), rest.trim()),
            _ => (None, body),
        };
        let (step, expect) = body.split_once("=>").or_else(|| body.split_once("->")).unwrap_or((body, ""));
        if screen.is_empty() {
            continue;
        }
        n += 1;
        if let Some(it) = item(format!("{}-{n}", slug(&screen)), &screen, step, expect, tag.as_deref()) {
            out.push(it);
        }
    }
    unique(out)
}

pub fn template(vi: bool) -> Vec<Value> {
    let rows: [(&str, &str, &str, &str, Option<&str>); 6] = if vi {
        [
            ("home-1", "Màn chính", "Mở app lần đầu", "Không crash, vào màn chính", None),
            ("ads-1", "Ads", "Inter / Native bị no-fill (unit hết hàng)", "Không treo, đi tiếp action next màn, màn loading ads không kẹt quá max 5s", Some("ads")),
            ("ads-2", "Ads", "Tắt mạng rồi mở app, bấm chỗ có ads", "Không crash, không spinner chặn cả màn, ads được bỏ qua", Some("ads")),
            ("ads-3", "Ads", "Ra home rồi quay lại app khi Inter đang show", "AOA không chồng lên Inter", Some("ads")),
            ("iap-1", "IAP", "Đang premium, mở lại app và đi các màn có ads", "Không thấy ads nào (AOA, Inter, Native, Banner)", Some("iap")),
            ("iap-2", "IAP", "Gỡ app, cài lại, bấm Khôi phục", "Premium trở lại, ads tắt", Some("iap")),
        ]
    } else {
        [
            ("home-1", "Home", "Open the app the first time", "No crash, lands on the home screen", None),
            ("ads-1", "Ads", "Inter / Native gets no-fill", "No hang, goes on to the next screen, the ads loading screen stays max 5s", Some("ads")),
            ("ads-2", "Ads", "Turn the network off, open the app, tap a spot with ads", "No crash, no full-screen spinner, ads are skipped", Some("ads")),
            ("ads-3", "Ads", "Go home and back while an Inter shows", "AOA never shows over the Inter", Some("ads")),
            ("iap-1", "IAP", "As premium, reopen the app and visit screens with ads", "No ads at all (AOA, Inter, Native, Banner)", Some("iap")),
            ("iap-2", "IAP", "Uninstall, reinstall, tap Restore", "Premium comes back, ads off", Some("iap")),
        ]
    };
    rows.iter().filter_map(|(id, s, st, e, t)| item(id.to_string(), s, st, e, *t)).collect()
}

pub fn template_file(vi: bool) -> String {
    let doc = json!({"version": 1, "items": template(vi)});
    serde_json::to_string_pretty(&doc).unwrap_or_default() + "\n"
}

pub fn fail_line(screen: &str, step: &str, note: &str) -> String {
    let note = clean(note, LINE_MAX);
    let head = format!("QA fail: {} / {}", clean(screen, 60), clean(step, 80));
    let full = if note.is_empty() { head } else { format!("{head}: {note}") };
    full.chars().take(LINE_MAX).collect()
}

pub fn is_stamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 15 && b[8] == b'-' && b.iter().enumerate().all(|(i, c)| i == 8 || c.is_ascii_digit())
}

fn md_cell(s: &str) -> String {
    clean(s, TEXT_MAX).replace('|', "/")
}

pub fn report_md(build: &str, when: &str, items: &[Value], results: &Value) -> (String, usize, usize) {
    let mut fails = 0;
    let mut done = 0;
    let mut rows = Vec::new();
    for it in items {
        let id = it["id"].as_str().unwrap_or("");
        let r = &results[id];
        let mark = r["mark"].as_str().filter(|m| MARKS.contains(m)).unwrap_or("-");
        if mark == "fail" {
            fails += 1;
        }
        if mark != "-" {
            done += 1;
        }
        let shot = r["shot"].as_str().map(|s| format!("[shot]({})", crate::util::basename(s))).unwrap_or_default();
        rows.push(format!("| {} | {} | {} | {} | {} | {} |", md_cell(it["screen"].as_str().unwrap_or("")), md_cell(it["step"].as_str().unwrap_or("")), md_cell(it["expect"].as_str().unwrap_or("")), mark.to_uppercase(), md_cell(r["note"].as_str().unwrap_or("")), shot));
    }
    let mut out = format!("# QA {}\n\n- Build: {}\n- Time: {}\n- Result: {} fail, {}/{} checked\n\n", md_cell(build), md_cell(build), md_cell(when), fails, done, items.len());
    out.push_str("| Screen | Step | Expect | Result | Note | Shot |\n|---|---|---|---|---|---|\n");
    for r in rows {
        out.push_str(&r);
        out.push('\n');
    }
    (out, fails, done)
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
