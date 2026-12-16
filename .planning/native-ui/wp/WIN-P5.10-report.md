# WIN-P5.10 report: launch picker, project switcher, layouts dialog, restore picker, close confirm, agent choice (Win GPUI)

Ngày 2026-12-17. Win có workspace model riêng (apps/win/src/features/workspace, prefs layouts), không dùng core-vm::workspace::WorkspaceModel; logic thuần của gói đặt trong `features/launch/` và dùng core-vm::workspace::restore cho restore.

## Bảng mã spec (audit)

| Mã | Trạng thái |
|---|---|
| LCH-001 chọn agent (Claude/Codex/Shell), model | CÓ (NewSessionView có sẵn từ SKELETON); DeepSeek chưa có |
| LCH-002 cảnh báo sắp chạm limit | THIẾU |
| LCH-003..005 template (chip, form, project defaults) | THIẾU |
| LCH-006 thư mục gần đây / yêu thích | THIẾU (chỉ chọn project trong rail tree) |
| LCH-007 tiếp tục session | THIẾU (có ResumeSheet riêng ở agent) |
| LCH-008 hàng mở nhanh | THIẾU |
| LCH-009 phím trong picker (Enter, Esc, Alt+M) | CÓ |
| LCH-010 chọn account | THIẾU |
| PRJ-001 Ctrl+Alt+P bước qua | PHẦN: bấm lại P (Shift lùi) bước được; "thả phím mở" THIẾU (gpui 0.3.16 không có hook modifiers cấp element); chưa có phím tắt |
| PRJ-002 ô tìm fuzzy, nhãn đang mở, nhánh, số cần bạn, số session | CÓ (không có sao yêu thích, "dùng lần cuối") |
| PRJ-003 Enter / Ctrl+Enter | CÓ |
| PRJ-004 mũi tên, PageUp/Down 8 hàng, Esc xoá ô rồi đóng | CÓ; Shift+Delete quên project THIẾU |
| PRJ-005 MRU 60, trống / không khớp có thông báo | PHẦN: 2 thông báo CÓ; MRU, nút "Mở thư mục" THIẾU |
| LAY-007..010 dialog layout: danh sách, mở, đổi tên, xoá có xác nhận, start-on-open | CÓ (LayoutsDialogView) |
| RST picker (core-vm RestorePicker) | CÓ view + logic; CHƯA nối vào startup (win chưa có nguồn LastWorkspace) |
| CLS-001 đóng không hỏi khi rảnh | CÓ (sẵn) |
| CLS-002 liệt kê pane bận, nút "Đóng N pane", Esc huỷ | CÓ (sửa confirm.rs, thêm focus handle, Esc) |
| CLS-003 file chưa lưu | THIẾU (phụ thuộc P6) |
| CLS-004/005 undo đóng, reopen | CÓ sẵn (Command::ReopenClosed) |
| CLS-006, CLS-007 | THIẾU |
| AGC-001/002 chọn agent nhận, chỉ điền không submit | CÓ (AgentChoiceView + Root::choose_agent, dùng input.insert) |
| FOC-001 trả focus | CÓ (close_overlay -> focus_active; test focus rời dialog) |

## Đã đổi

- Mới `features/launch/`: `switcher.rs` + `switcher_view.rs`, `layouts_dialog.rs` + `layouts_view.rs`, `agent_choice.rs`, `restore_view.rs`; `mod.rs` export.
- Mới `app/root_launch.rs`: `open_project_switcher(back)`, `open_layouts_dialog`, `choose_agent(text)`, `open_restore_picker(.., on_choose)`; `app/mod.rs` +1 dòng.
- `app/confirm.rs`: `ConfirmClose.busy` (liệt kê tiêu đề pane bận), nút "Đóng N pane", focus + Esc huỷ. `app/root.rs`: field `confirm_focus` + truyền vào render (tối thiểu, 3 dòng).
- i18n `i18n/p5/{en,vi}.json` 36 key.
- Test: `tests/launch_p510.rs` 8 gpui test; 15 unit test (switcher, layouts_dialog, agent_choice, restore_view).

## Edge case

Không có project (thông báo riêng, Enter không làm gì); 300 project (render cửa sổ 40 hàng theo selection); layout trùng tên (đổi tên bị từ chối, giữ bản gốc); folder cũ đã mất (restore: hàng gập "folder missing", không bao giờ vào kết quả, chỉ còn gone thì LayoutOnly); đóng khi agent chạy (liệt kê pane bận); Esc giữa chừng (rename -> disarm xoá -> đóng; switcher xoá ô rồi đóng); focus trả lại.

## Test

`cargo test --locked -j 8 --no-fail-fast`: xanh trừ 2 fail có sẵn (file_link_opens_files_viewer_at_line, window_frame startup_options...). `cargo clippy --locked -j 8 --all-targets -- -D warnings`: sạch. Lần đầu `arch::features_use_kit_and_tokens_only` bắt `gpui::px`, đã đổi sang token.

## Nhìn

CHƯA NHÌN: không chụp ảnh dark/light (chưa chạy app debug / snapshot, tránh đụng cửa sổ chung). Cần chủ nhân duyệt 4 dialog.

## Hot file cần thêm

- `app/commands.rs` + `keymap_cmd.rs`: Command `ProjectSwitcher` (Ctrl+Alt+P, Shift lùi) gọi `open_project_switcher`; `LayoutsDialog` gọi `open_layouts_dialog`; palette hiện chỉ có Save/Open/Delete layout.
- Nối `choose_agent` vào Browser handoff khi có (P5.15); nối `open_restore_picker` vào startup khi có nguồn last-workspace.
- Treo: template LCH-003..005, recent/favorite LCH-006, quick-open LCH-008, account LCH-010, "thả phím mở" PRJ-001, CLS-003/006/007.

## Vòng 1 review

- MED 1 (confirm.rs): `busy` và `live` tính từ `picked` sau filter (đúng tập pane sẽ đóng).
- MED 2 (restore_view.rs): `toggle_all_live` (pure): mọi key không gone đã chọn thì bỏ hết, không thì chọn hết key không gone; test sửa.
- LOW đã làm: `(Run, None)` kèm gone -> LayoutOnly; xoá layout theo index (`remove_at`, armed lưu index); đổi tên trùng không phân biệt hoa thường (tên chính nó đổi hoa thường vẫn được); click hàng khi đang đổi tên thì huỷ đổi tên; Open xoá armed.
- Agent choice: `PaneInput::insert` thật (term/pane_input.rs) dùng `paste_bytes` = bracketed paste, trim cuối nhưng giữ `\n` giữa nội dung. Nay `choose_agent` gộp thành 1 dòng (`single_line`, test) trước khi insert.
- Chưa làm: đánh giá lại trạng thái pane lúc bấm xác nhận; toast khi `fill_session` lỗi (fill_session chạy nền, không trả kết quả, cần đổi root_agent.rs); nhãn "Restore and run N" còn đếm cả project gone.
- Hot file cần thêm (root_ops.rs của inbox): `close_overlay` đã `focus_active` khi page Workspace; không đủ khi overlay mở từ page khác (focus không trả về trigger). Đề xuất patch: lưu `prev_focus: Option<FocusHandle>` lúc mở overlay, `close_overlay` gọi `window.focus(prev)` nếu còn, else focus_active.
- Test: cargo test full chỉ còn 2 fail có sẵn; clippy -D warnings sạch.
