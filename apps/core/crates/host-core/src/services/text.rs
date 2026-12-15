pub struct Text {
    pub hidden_toast: &'static str,
    pub reply_placeholder: &'static str,
    pub reply_send: &'static str,
    pub break_title: &'static str,
    pub break_body: &'static str,
    pub menu_open: &'static str,
    pub menu_dismiss: &'static str,
    pub kind_ask: &'static str,
    pub kind_permission: &'static str,
    pub kind_plan: &'static str,
    pub kind_picker: &'static str,
    pub kind_approval: &'static str,
}

const EN: Text = Text {
    hidden_toast: "New notification (content hidden while sharing the screen)",
    reply_placeholder: "Type a reply",
    reply_send: "Send",
    break_title: "Time for a short break",
    break_body: "Drink some water, stand up and walk around for a few minutes. Next reminder in {n} minutes.",
    menu_open: "Open",
    menu_dismiss: "Dismiss",
    kind_ask: "The agent has a question",
    kind_permission: "Permission needed",
    kind_plan: "A plan needs your approval",
    kind_picker: "Choose an option",
    kind_approval: "Approval needed",
};

const VI: Text = Text {
    hidden_toast: "Có thông báo mới (ẩn nội dung khi đang chia sẻ màn hình)",
    reply_placeholder: "Nhập câu trả lời",
    reply_send: "Gửi",
    break_title: "Nghỉ một chút nhé",
    break_body: "Uống một cốc nước, đứng dậy đi lại vài phút. {n} phút nữa sẽ nhắc tiếp.",
    menu_open: "Mở",
    menu_dismiss: "Đóng",
    kind_ask: "Agent đang hỏi",
    kind_permission: "Cần cấp quyền",
    kind_plan: "Một kế hoạch đang chờ duyệt",
    kind_picker: "Chọn một mục",
    kind_approval: "Cần duyệt",
};

pub fn text(locale: &str) -> &'static Text {
    if locale == "vi" {
        &VI
    } else {
        &EN
    }
}
