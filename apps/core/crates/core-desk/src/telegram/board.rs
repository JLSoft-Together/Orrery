use super::text::esc;
use super::text_board::tb;
use serde_json::Value;

pub const BOARD_ROWS: usize = 8;
pub const BOARD_EDIT_MS: i64 = 60_000;
pub const BOARD_TTL_MS: i64 = 12 * 3_600_000;
pub const BOARDS_MAX: usize = 5;
pub const MUTE_MS: i64 = 2 * 3_600_000;

#[derive(Clone, Debug, Default)]
pub struct Board {
    pub chat: String,
    pub thread: Option<i64>,
    pub message_id: i64,
    pub page: usize,
    pub opened: i64,
    pub at: i64,
    pub html: String,
    pub keys: Value,
    pub row_keys: Vec<(String, [String; 3])>,
    pub page_keys: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoardRow {
    pub label: String,
    pub working: i64,
    pub waiting: i64,
    pub idle: i64,
    pub known: bool,
    pub muted_until: Option<String>,
}

pub fn pages(rows: usize) -> usize {
    rows.div_ceil(BOARD_ROWS).max(1)
}

pub fn clamp_page(page: i64, rows: usize) -> usize {
    page.clamp(0, pages(rows) as i64 - 1) as usize
}

pub fn page_range(page: usize, rows: usize) -> std::ops::Range<usize> {
    let start = (page * BOARD_ROWS).min(rows);
    start..(start + BOARD_ROWS).min(rows)
}

pub fn row_from(label: &str, panes: Option<&[Value]>, muted_until: Option<String>) -> BoardRow {
    let Some(panes) = panes else { return BoardRow { label: label.into(), muted_until, ..BoardRow::default() } };
    let n = |s: &str| panes.iter().filter(|p| p["status"] == s).count() as i64;
    let (working, waiting) = (n("working"), n("waiting"));
    BoardRow { label: label.into(), working, waiting, idle: panes.len() as i64 - working - waiting, known: true, muted_until }
}

pub fn row_line(vi: bool, r: &BoardRow) -> String {
    let icon = if !r.known {
        "❔"
    } else if r.waiting > 0 {
        "🟡"
    } else if r.working > 0 {
        "🟢"
    } else if r.idle > 0 {
        "⚪"
    } else {
        "⚫"
    };
    let body = if !r.known {
        tb(vi, "boardUnknown").to_string()
    } else if r.working + r.waiting + r.idle == 0 {
        tb(vi, "boardNoPane").to_string()
    } else {
        let mut parts = vec![format!("{} pane", r.working + r.waiting + r.idle)];
        if r.waiting > 0 {
            parts.push(format!("{} {}", r.waiting, tb(vi, "boardWaiting")));
        }
        if r.working > 0 {
            parts.push(format!("{} {}", r.working, tb(vi, "boardWorking")));
        }
        parts.join(", ")
    };
    let mute = r.muted_until.as_deref().map(|t| format!(", 🔕 {} {t}", tb(vi, "mutedTo"))).unwrap_or_default();
    format!("{icon} <b>{}</b> - {body}{mute}", esc(&r.label))
}

pub fn board_html(vi: bool, at: &str, page: usize, rows: &[BoardRow]) -> String {
    let total = pages(rows.len());
    let page = page.min(total - 1);
    let head = if total > 1 { super::text_board::board_head_paged(vi, at, page + 1, total) } else { super::text_board::board_head(vi, at) };
    if rows.is_empty() {
        return format!("{head}\n{}", tb(vi, "noProjects"));
    }
    let mut lines = vec![head];
    lines.extend(rows[page_range(page, rows.len())].iter().map(|r| row_line(vi, r)));
    lines.join("\n")
}

pub fn muted(list: &[(String, i64)], project: &str, now: i64) -> Option<i64> {
    list.iter().find(|(p, until)| p == project && *until > now).map(|(_, u)| *u)
}

pub fn toggle_mute(list: &mut Vec<(String, i64)>, project: &str, now: i64) -> Option<i64> {
    list.retain(|(_, until)| *until > now);
    if list.iter().any(|(p, _)| p == project) {
        list.retain(|(p, _)| p != project);
        return None;
    }
    let until = now + MUTE_MS;
    list.push((project.to_string(), until));
    Some(until)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pages_hold_eight_rows() {
        assert_eq!((pages(0), pages(8), pages(9), pages(17)), (1, 1, 2, 3));
        assert_eq!(page_range(1, 9), 8..9);
        assert_eq!(page_range(5, 9), 9..9);
        assert_eq!((clamp_page(-1, 9), clamp_page(7, 9)), (0, 1));
        let rows: Vec<BoardRow> = (0..9).map(|i| row_from(&format!("p{i}"), Some(&[][..]), None)).collect();
        let first = board_html(false, "14:05", 0, &rows);
        assert_eq!(first.lines().count(), 9);
        assert!(first.starts_with("📋 Projects, 14:05 (page 1/2)"));
        let second = board_html(false, "14:05", 1, &rows);
        assert_eq!(second.lines().count(), 2);
        assert!(second.contains("p8"));
        assert_eq!(board_html(true, "08:00", 0, &[]).lines().count(), 2);
    }

    #[test]
    fn row_shows_status_icon_and_text() {
        let panes = [json!({"status": "working"}), json!({"status": "waiting"}), json!({"status": "idle"})];
        let r = row_from("App<1>", Some(&panes), Some("16:05".into()));
        assert_eq!(row_line(false, &r), "🟡 <b>App&lt;1&gt;</b> - 3 pane, 1 waiting for you, 1 running, 🔕 muted until 16:05");
        assert_eq!(row_line(true, &row_from("B", Some(&[][..]), None)), "⚫ <b>B</b> - không có pane");
        assert_eq!(row_line(true, &row_from("C", None, None)), "❔ <b>C</b> - chưa đọc được trạng thái");
        assert_eq!(row_line(true, &row_from("D", Some(&[json!({"status": "idle"})]), None)), "⚪ <b>D</b> - 1 pane");
    }

    #[test]
    fn mute_toggles_and_expires() {
        let mut list = Vec::new();
        assert_eq!(toggle_mute(&mut list, "/p", 0), Some(MUTE_MS));
        assert_eq!(muted(&list, "/p", MUTE_MS - 1), Some(MUTE_MS));
        assert_eq!(muted(&list, "/p", MUTE_MS), None);
        assert_eq!(toggle_mute(&mut list, "/p", 10), None);
        assert!(list.is_empty());
        toggle_mute(&mut list, "/p", 0);
        assert_eq!(toggle_mute(&mut list, "/p", MUTE_MS + 1), Some(MUTE_MS * 2 + 1));
    }
}
