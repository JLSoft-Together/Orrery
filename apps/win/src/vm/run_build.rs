use crate::vm::channels::{num_of, str_of};
use crate::vm::status::Status;
use serde_json::Value;

const RANKS: [&str; 4] = ["ok", "unknown", "warn", "fail"];
pub const FILE_ROWS: usize = 10;

pub fn check_status(id: &str) -> (&'static str, Status) {
    match id {
        "ok" => ("ok", Status::Done),
        "warn" => ("warn", Status::Waiting),
        "fail" => ("fail", Status::Error),
        _ => ("unknown", Status::Unknown),
    }
}

pub fn trend(id: &str) -> (&'static str, Status) {
    match id {
        "worse" => ("worse", Status::Waiting),
        "better" => ("better", Status::Done),
        "same" => ("same", Status::Idle),
        _ => ("na", Status::Unknown),
    }
}

pub fn status_of_rank(rank: f64) -> &'static str {
    RANKS.get(rank as usize).copied().unwrap_or("unknown")
}

pub fn bytes(b: f64) -> String {
    let a = b.abs();
    if a >= 1_048_576.0 {
        format!("{:.2} MB", b / 1_048_576.0)
    } else if a >= 1024.0 {
        format!("{:.1} KB", b / 1024.0)
    } else {
        format!("{b:.0} B")
    }
}

pub fn change(before: f64, after: f64, show: impl Fn(f64) -> String) -> String {
    let d = after - before;
    let delta = if d > 0.0 { format!(" (+{})", show(d)) } else if d < 0.0 { format!(" ({})", show(d)) } else { String::new() };
    format!("{} > {}{delta}", show(before), show(after))
}

pub fn words(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

pub fn param(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(_) => words(v).join(", "),
        other => other.to_string(),
    }
}

pub fn version(e: &Value) -> String {
    match (str_of(e, "versionName"), str_of(e, "versionCode")) {
        (Some(n), Some(c)) => format!("{n} ({c})"),
        (Some(n), None) => n.to_owned(),
        (None, Some(c)) => format!("({c})"),
        (None, None) => String::new(),
    }
}

pub fn identity(e: &Value) -> String {
    let mut parts = vec![str_of(e, "applicationId").unwrap_or("").to_owned(), version(e)];
    if let Some(s) = num_of(e, "fileSize") {
        parts.push(bytes(s));
    }
    parts.retain(|p| !p.is_empty());
    parts.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn formats_deltas_and_never_invents_missing_fields() {
        assert_eq!(change(1_048_576.0, 2_097_152.0, bytes), "1.00 MB > 2.00 MB (+1.00 MB)");
        assert_eq!(change(2048.0, 1024.0, bytes), "2.0 KB > 1.0 KB (-1.0 KB)");
        assert_eq!(identity(&json!({})), "");
        assert_eq!(identity(&json!({ "applicationId": "a.b", "versionCode": "3" })), "a.b | (3)");
        assert_eq!((status_of_rank(3.0), check_status("x").0, trend("zz").0), ("fail", "unknown", "na"));
    }
}
