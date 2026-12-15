use super::dto_marks::LimitHit;
use serde::{Deserialize, Serialize};

pub const RESUME_TEXT_MAX: usize = 2000;
pub const RESET_GRACE_MS: i64 = 15_000;
pub const STALE_MS: i64 = 6 * 3_600_000;
pub const MAX_DELAY_MS: i64 = 2_147_000_000;
pub const ENTRIES_MAX: usize = 100;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ResumeEntry {
    pub pane: String,
    pub text: String,
    pub at: i64,
    pub created_at: i64,
}

pub fn parse_ms(iso: &str) -> Option<i64> {
    iso.parse::<jiff::Timestamp>().ok().map(|t| t.as_millisecond())
}

pub fn reset_at_of(hit: Option<&LimitHit>, now_ms: i64) -> Option<i64> {
    let at = hit?.resets_at.as_deref().and_then(parse_ms)?;
    (at + RESET_GRACE_MS > now_ms).then_some(at)
}

pub fn clean_text(text: &str) -> String {
    let one: String = text.split(['\r', '\n']).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    one.trim().chars().take(RESUME_TEXT_MAX).collect()
}

pub fn upsert(list: &mut Vec<ResumeEntry>, entry: ResumeEntry) {
    list.retain(|e| e.pane != entry.pane);
    list.push(entry);
}

pub fn without(list: &mut Vec<ResumeEntry>, pane: &str) {
    list.retain(|e| e.pane != pane);
}

pub fn next_fire(list: &[ResumeEntry]) -> Option<i64> {
    list.iter().map(|e| e.at).min()
}

pub fn split_due(list: &[ResumeEntry], now_ms: i64) -> (Vec<ResumeEntry>, Vec<ResumeEntry>) {
    list.iter().cloned().partition(|e| e.at <= now_ms)
}

pub fn fill_order(mut due: Vec<ResumeEntry>) -> Vec<ResumeEntry> {
    due.sort_by_key(|e| std::cmp::Reverse(e.created_at));
    due
}

pub fn delay_to(at: i64, now_ms: i64) -> i64 {
    (at - now_ms).clamp(0, MAX_DELAY_MS)
}

pub fn sanitize(list: &[ResumeEntry], now_ms: i64) -> Vec<ResumeEntry> {
    list.iter()
        .filter(|e| e.pane.len() <= 200)
        .map(|e| ResumeEntry { text: clean_text(&e.text), ..e.clone() })
        .filter(|e| !e.text.is_empty() && e.at > now_ms - STALE_MS)
        .take(ENTRIES_MAX)
        .collect()
}

pub fn entry_for(pane: &str, text: &str, reset_at: i64, now_ms: i64) -> Option<ResumeEntry> {
    let text = clean_text(text);
    (!text.is_empty()).then(|| ResumeEntry { pane: pane.to_owned(), text, at: reset_at + RESET_GRACE_MS, created_at: now_ms })
}

pub fn reset_label(at_ms: i64, now_ms: i64, weekdays: &[&str; 7]) -> String {
    let tz = jiff::tz::TimeZone::system();
    let (Ok(at), Ok(now)) = (jiff::Timestamp::from_millisecond(at_ms), jiff::Timestamp::from_millisecond(now_ms)) else { return String::new() };
    let (a, n) = (at.to_zoned(tz.clone()), now.to_zoned(tz));
    let time = format!("{:02}:{:02}", a.hour(), a.minute());
    if a.date() == n.date() { time } else { format!("{} {time}", weekdays[a.weekday().to_monday_zero_offset() as usize]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(pane: &str, at: i64, created: i64) -> ResumeEntry {
        ResumeEntry { pane: pane.into(), text: "go on".into(), at, created_at: created }
    }

    #[test]
    fn reset_at_needs_a_future_reset_with_grace() {
        let hit = LimitHit { resets_at: Some("2026-12-15T12:00:00Z".into()), ..Default::default() };
        let at = parse_ms("2026-12-15T12:00:00Z").unwrap();
        assert_eq!(reset_at_of(Some(&hit), at - 1000), Some(at));
        assert_eq!(reset_at_of(Some(&hit), at + 10_000), Some(at));
        assert_eq!(reset_at_of(Some(&hit), at + 16_000), None);
        assert_eq!(reset_at_of(None, at), None);
        assert_eq!(reset_at_of(Some(&LimitHit::default()), at), None);
    }

    #[test]
    fn text_is_one_line_and_capped() {
        assert_eq!(clean_text("  a\r\nb\n\nc  "), "a b c");
        assert_eq!(clean_text(&"x".repeat(3000)).len(), RESUME_TEXT_MAX);
        assert!(entry_for("p", " \n ", 0, 0).is_none());
        assert_eq!(entry_for("p", "go", 1000, 5).map(|e| e.at), Some(1000 + RESET_GRACE_MS));
    }

    #[test]
    fn schedule_ops_follow_web_rules() {
        let mut list = vec![e("a", 100, 1), e("b", 50, 2)];
        upsert(&mut list, e("a", 30, 3));
        assert_eq!(list.len(), 2);
        assert_eq!(next_fire(&list), Some(30));
        let (due, rest) = split_due(&list, 60);
        assert_eq!((due.len(), rest.len()), (2, 0));
        assert_eq!(fill_order(due).iter().map(|e| e.pane.as_str()).collect::<Vec<_>>(), vec!["a", "b"]);
        without(&mut list, "a");
        assert_eq!(list.len(), 1);
        assert_eq!(delay_to(i64::MAX / 2, 0), MAX_DELAY_MS);
        assert_eq!(delay_to(5, 10), 0);
    }

    #[test]
    fn stale_entries_are_dropped() {
        let now = 10 * STALE_MS;
        let list = vec![e("old", now - STALE_MS - 1, 0), e("ok", now - 1000, 0), ResumeEntry { text: "\n".into(), ..e("blank", now, 0) }];
        assert_eq!(sanitize(&list, now).iter().map(|e| e.pane.as_str()).collect::<Vec<_>>(), vec!["ok"]);
    }

    #[test]
    fn label_is_time_today_and_weekday_otherwise() {
        let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        let now = jiff::Timestamp::now().as_millisecond();
        assert_eq!(reset_label(now, now, &days).len(), 5);
        assert!(reset_label(now + 3 * 86_400_000, now, &days).len() > 5);
    }
}
