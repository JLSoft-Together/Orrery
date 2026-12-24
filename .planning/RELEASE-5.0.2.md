# RELEASE 5.0.2

Ngày 2026-12-24.

## Tiếng Việt

Bản sửa lỗi cho terminal trong session, trên Windows và macOS, sau một lượt soát lại toàn bộ phím, chuột, clipboard.

> **Trên Windows:** bấm cập nhật ngay trong app. **Điện thoại** không đổi chức năng.

- Hết treo app khi chèn hoặc chạy lệnh từ Lịch sử lệnh (Windows).
- Click và kéo chuột dùng được trong vim, htop, lazygit; giữ Shift để chọn chữ (Windows).
- Kéo tệp vào pane nào thì đường dẫn dán vào pane đó (Windows).
- Kéo chọn chữ ra ngoài pane vẫn chọn tiếp (Windows).
- Copy nhiều dòng không còn bị dính dòng khi session có link.
- Mở lại session không còn gõ ký tự rác vào agent, không chép đè clipboard (Windows).
- Đóng tab lúc đang mở không còn để sót process chạy ngầm (Windows).
- Đóng menu More của pane thì gõ tiếp được ngay (Windows).
- Bộ gõ tiếng Việt không còn vẽ chữ đang gõ lên dòng lịch sử khi đang cuộn lên (Windows).
- Option + Enter xuống dòng trong Claude, Codex (macOS).
- Ctrl + Insert copy, Shift + Insert dán (Windows).
- Kéo nhiều tệp từ Finder không còn dính đường dẫn (macOS).
- Đổi tab không còn làm terminal vẽ lại khung prompt (macOS).
- Link có ngoặc ở cuối được nhận đúng.
- Bấm chọn trên menu của Claude, Codex chỉ gửi khi menu trên màn chưa đổi.
- Tạm ẩn trang Quỹ đạo vì ít dùng; chế độ Compact giữ nguyên.

## English

Fixes for the terminal inside sessions, on Windows and macOS, after a full review of keys, mouse and clipboard.

- Fixed a freeze when inserting or running a command from Command History (Windows).
- Mouse clicks and drags work in vim, htop and lazygit, hold Shift to select text (Windows).
- Files dropped on a split pane go to that pane (Windows).
- Dragging a selection past the edge of a pane keeps selecting (Windows).
- Copying several lines keeps the line breaks in sessions that printed links.
- Reopening a session no longer types stray characters into the agent or overwrites the clipboard (Windows).
- Closing a tab while it is still opening no longer leaves a process behind (Windows).
- Closing the pane More menu returns typing to the terminal (Windows).
- The IME preview no longer draws over history lines while scrolled up (Windows).
- Option + Enter adds a new line in Claude and Codex (macOS).
- Ctrl + Insert copies and Shift + Insert pastes (Windows).
- Several files dragged from Finder no longer run together (macOS).
- Switching tabs no longer makes the terminal redraw the prompt frame (macOS).
- Links ending in a bracket are detected correctly.
- Picking a choice on a Claude or Codex menu is sent only while that menu is still on screen.
- The Orbit page is hidden for now; Compact mode stays.
