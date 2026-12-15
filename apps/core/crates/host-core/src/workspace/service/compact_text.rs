use serde_json::Value;

use super::text::fill;

const PROMPT_EN: &str = "Prepare for /compact: write a handoff to `{file}` (create the folder if needed) covering what you are working on, how far it got, key decisions and constraints, the files to re-read, and the next steps in order, enough that after compacting, reading this file is all it takes to continue. Stop once it is written and do nothing else.";
const PROMPT_VI: &str = "Chuẩn bị /compact: viết handoff vào `{file}` (tạo thư mục nếu chưa có), gồm việc đang làm, đã xong tới đâu, các quyết định và ràng buộc quan trọng, các file cần đọc lại, và các bước tiếp theo theo thứ tự, đủ để sau compact chỉ cần đọc file này là làm tiếp được. Viết xong thì dừng lại, không làm thêm việc gì khác.";

const TABLE: [(&str, &str, &str); 11] = [
    ("workspace.compact.resume", "Read `{file}` and continue.", "Đọc `{file}` rồi làm tiếp."),
    ("workspace.compact.said.cancelled", "Compact cancelled for {name}", "Đã huỷ compact của {name}"),
    ("workspace.compact.said.manual", "You typed in {name}: Compact stops sending by itself, press Enter yourself", "Anh vừa gõ trong {name}: Compact không tự gửi nữa, anh tự nhấn Enter"),
    ("workspace.compact.said.missing", "{name} went idle without writing {file}", "{name} đã dừng nhưng chưa ghi {file}"),
    ("workspace.compact.said.ready", "Handoff written. /compact is typed in {name}, press Enter to run it", "Handoff đã xong. Đã gõ sẵn /compact trong {name}, bấm Enter để chạy"),
    ("workspace.compact.said.readyAuto", "Handoff written. Running /compact in {name}", "Handoff đã xong. Đang chạy /compact trong {name}"),
    ("workspace.compact.said.resumed", "{name} compacted. Typed the line that reads the handoff", "{name} đã compact. Đã điền sẵn lệnh đọc handoff"),
    ("workspace.compact.said.resumedAuto", "{name} compacted. Sending the line that reads the handoff", "{name} đã compact. Đang gửi dòng đọc handoff"),
    ("workspace.compact.said.started", "Asked {name} to write a handoff", "Đã yêu cầu {name} viết handoff"),
    ("workspace.compact.said.timeout", "Compact on {name} took too long: stopped sending by itself, press Enter yourself", "Compact của {name} quá lâu: dừng tự gửi, anh tự nhấn Enter"),
    ("workspace.compact.prompt", PROMPT_EN, PROMPT_VI),
];

pub fn translate(locale: &str, key: &str, params: Option<&Value>) -> String {
    let vi = locale.starts_with("vi");
    let Some((_, en, vi_text)) = TABLE.iter().find(|(k, _, _)| *k == key) else { return key.to_owned() };
    let template = if vi { vi_text } else { en };
    let get = |k: &str| params.and_then(|p| p.get(k)).and_then(Value::as_str).unwrap_or("").to_owned();
    let (file, name) = (get("file"), get("name"));
    fill(template, &[("file", &file), ("name", &name)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn fills_and_falls_back_to_the_key() {
        assert_eq!(translate("en", "workspace.compact.resume", Some(&json!({ "file": "/a.md" }))), "Read `/a.md` and continue.");
        assert_eq!(translate("vi-VN", "workspace.compact.resume", Some(&json!({ "file": "/a.md" }))), "Đọc `/a.md` rồi làm tiếp.");
        assert_eq!(translate("en", "workspace.compact.nope", None), "workspace.compact.nope");
    }
}
