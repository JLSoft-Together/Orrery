use super::text::esc;

pub fn dur(vi: bool, ms: f64) -> String {
    let m = super::jsx::round(ms / 60_000.0).max(0);
    if m < 60 {
        if vi { format!("{m} phút") } else { format!("{m} min") }
    } else {
        format!("{}h{:02}", m / 60, m % 60)
    }
}

pub fn tb(vi: bool, key: &str) -> &'static str {
    match (vi, key) {
        (false, "briefEmpty") => "No activity in this window.",
        (false, "ran") => "ran",
        (false, "waited") => "waited",
        (false, "paneWorking") => "pane working",
        (false, "paneWaiting") => "waiting for you",
        (false, "noProjects") => "No project is connected to a topic of this group yet.",
        (false, "openNone") => "No pane is unfinished right now.",
        (false, "waitNone") => "No pane is waiting for you.",
        (false, "openHead") => "🧩 Unfinished panes, tap one to open it on the computer:",
        (false, "waitHead") => "🙋 Waiting for you, tap one to open it on the computer:",
        (false, "boardOwner") => "Only the paired owner can open the board.",
        (false, "boardUnknown") => "status not read yet",
        (false, "boardNoPane") => "no pane",
        (false, "boardWaiting") => "waiting for you",
        (false, "boardWorking") => "running",
        (false, "mutedTo") => "muted until",
        (false, "unmuted") => "reports are back on.",
        (false, "noPane") => "No open pane in this project.",
        (true, "briefEmpty") => "Không có hoạt động nào trong khoảng này.",
        (true, "ran") => "chạy",
        (true, "waited") => "chờ",
        (true, "paneWorking") => "pane đang làm",
        (true, "paneWaiting") => "pane chờ bạn",
        (true, "noProjects") => "Group này chưa có topic nào nối với project.",
        (true, "openNone") => "Không có pane nào đang dở.",
        (true, "waitNone") => "Không có pane nào chờ bạn.",
        (true, "openHead") => "🧩 Pane đang dở, bấm để mở trên máy:",
        (true, "waitHead") => "🙋 Đang chờ bạn, bấm để mở trên máy:",
        (true, "boardOwner") => "Chỉ chủ nhân đã ghép mới mở được bảng.",
        (true, "boardUnknown") => "chưa đọc được trạng thái",
        (true, "boardNoPane") => "không có pane",
        (true, "boardWaiting") => "chờ bạn",
        (true, "boardWorking") => "đang chạy",
        (true, "mutedTo") => "tắt tiếng tới",
        (true, "unmuted") => "đã bật lại thông báo.",
        (true, "noPane") => "Project này không có pane nào đang mở.",
        _ => "",
    }
}

pub fn more_projects(vi: bool, n: usize) -> String {
    if vi { format!("+{n} project khác") } else { format!("+{n} more projects") }
}

pub fn night_head(vi: bool, from: &str) -> String {
    if vi { format!("🌙 <b>Bản tin</b> từ {from}") } else { format!("🌙 <b>Summary</b> since {from}") }
}

pub fn hourly_head(vi: bool, from: &str) -> String {
    if vi { format!("🕐 <b>Bản tin theo giờ</b> từ {from}") } else { format!("🕐 <b>Hourly summary</b> since {from}") }
}

pub fn board_head(vi: bool, at: &str) -> String {
    if vi { format!("📋 Bảng project, {at}") } else { format!("📋 Projects, {at}") }
}

pub fn board_head_paged(vi: bool, at: &str, page: usize, pages: usize) -> String {
    if vi { format!("📋 Bảng project, {at} (trang {page}/{pages})") } else { format!("📋 Projects, {at} (page {page}/{pages})") }
}

pub fn muted_toast(vi: bool, label: &str, until: &str) -> String {
    if vi { format!("🔕 {}: tắt báo xong / chờ tới {until}, lỗi vẫn báo.", esc(label)) } else { format!("🔕 {}: done and waiting reports muted until {until}; errors still come.", esc(label)) }
}

pub fn unmuted_toast(vi: bool, label: &str) -> String {
    format!("🔔 {}: {}", esc(label), tb(vi, "unmuted"))
}

pub fn board_label(vi: bool, kind: &str) -> &'static str {
    match (kind, vi) {
        ("dp", false) => "🧩 Unfinished panes",
        ("dp", true) => "🧩 Pane đang dở",
        ("wq", false) => "🙋 Waiting for me",
        ("wq", true) => "🙋 Việc chờ tôi",
        ("bt", _) => "📜",
        ("bs", _) => "⏹",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_and_every_key_has_both_languages() {
        assert_eq!((dur(false, 0.0), dur(true, 59.0 * 60_000.0), dur(false, 125.0 * 60_000.0)), ("0 min".into(), "59 phút".into(), "2h05".into()));
        for k in ["briefEmpty", "ran", "waited", "paneWorking", "paneWaiting", "noProjects", "openNone", "waitNone", "openHead", "waitHead", "boardOwner", "boardUnknown", "boardNoPane", "boardWaiting", "boardWorking", "mutedTo", "unmuted", "noPane"] {
            assert!(!tb(false, k).is_empty() && !tb(true, k).is_empty(), "{k}");
        }
        assert_eq!(muted_toast(false, "a<b", "16:05"), "🔕 a&lt;b: done and waiting reports muted until 16:05; errors still come.");
    }
}
