pub struct Text {
    pub tg_note: &'static str,
    pub tg_toast: &'static str,
    pub phone_note: &'static str,
    pub open: &'static str,
    pub close: &'static str,
    pub rename: &'static str,
    pub alias: &'static str,
    pub alias_clear: &'static str,
    pub moved: &'static str,
    pub reopen: &'static str,
    pub send: &'static str,
    pub keys: &'static str,
    pub close_title: &'static str,
    pub close_busy: &'static str,
    pub close_dirty: &'static str,
    pub close_ok: &'static str,
    pub cancel: &'static str,
    pub hand_back: &'static str,
    pub compact: &'static str,
    pub handoff: &'static str,
    pub merge: &'static str,
}

const EN: Text = Text {
    tg_note: "Telegram from {from}: {text}",
    tg_toast: "Telegram message sent to {name}",
    phone_note: "\u{1F4F1} {device}: {text}",
    open: "opened {name}",
    close: "closed {name}",
    rename: "renamed a tab to \"{name}\"",
    alias: "renamed a session to \"{name}\"",
    alias_clear: "cleared a session name",
    moved: "moved {name} to another tab",
    reopen: "reopened {n} closed pane(s)",
    send: "sent a prompt to {name}",
    keys: "answered {name} with {key}",
    close_title: "Close {name}?",
    close_busy: "An agent or command is still running there and will stop.",
    close_dirty: "Unsaved changes will be saved first.",
    close_ok: "Close",
    cancel: "Cancel",
    hand_back: "DeepSeek handed its work back to {name}",
    compact: "started Compact on {name}",
    handoff: "prefilled handoff {file} in {name} (not submitted)",
    merge: "typed the merge command for WP-{n} into a shell (not submitted)",
};

const VI: Text = Text {
    tg_note: "Telegram từ {from}: {text}",
    tg_toast: "Đã gửi tin Telegram vào {name}",
    phone_note: "\u{1F4F1} {device}: {text}",
    open: "mở {name}",
    close: "đóng {name}",
    rename: "đổi tên tab thành \"{name}\"",
    alias: "đổi tên session thành \"{name}\"",
    alias_clear: "xoá tên session",
    moved: "chuyển {name} sang tab khác",
    reopen: "mở lại {n} pane đã đóng",
    send: "gửi prompt cho {name}",
    keys: "trả lời {name} bằng {key}",
    close_title: "Đóng {name}?",
    close_busy: "Agent hoặc lệnh vẫn đang chạy ở đó và sẽ dừng.",
    close_dirty: "Thay đổi chưa lưu sẽ được lưu trước.",
    close_ok: "Đóng",
    cancel: "Huỷ",
    hand_back: "DeepSeek đã trả việc lại cho {name}",
    compact: "chạy Compact cho {name}",
    handoff: "điền sẵn handoff {file} vào {name} (chưa gửi)",
    merge: "gõ sẵn lệnh merge gói WP-{n} vào shell (chưa gửi)",
};

pub fn text(locale: &str) -> &'static Text {
    if locale.starts_with("vi") {
        &VI
    } else {
        &EN
    }
}

pub fn fill(template: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = template.to_owned();
    for (k, v) in pairs {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}
