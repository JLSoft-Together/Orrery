# WIN-P4.6 report: compact, command panel, card focus (đổi tên, ghi chú), banner + nợ khoá (machine, id)

Trạng thái: PARTIAL (code + test xanh; CHƯA NHÌN; một số dòng MON thiếu dữ liệu / API).

## Bảng mã spec

| Dòng | Trước | Sau |
|---|---|---|
| MON-024 đổi tên inline (Enter lưu, Esc huỷ, lỗi offline alert) | rail có, Orbit không | CÓ: bấm tên trên card / hàng list / hàng Done, F2, menu "Đổi tên"; `kit::TextInput` (IME); rỗng = về tên gốc; trùng tên cũ = không gửi lệnh; offline hiện notice lỗi `card.renameFailed`; peer không đổi được |
| MON-024 ghi chú qua menu chuột phải, không Sheet | THIẾU | CÓ: mục "Ghi chú" mở popover (thêm, sửa, xoá, đếm ký tự, Enter lưu, Esc huỷ); max `NOTE_MAX` 1000 cắt bằng `clean_note`; local only |
| MON-025 phần mở rộng card focus | detail panel (agents, timeline, files, activity) | thêm ghi chú + chip signals; CHƯA: mode / diff / cost / tokens tách Codex / ContextRing trong detail |
| MON-026 signals | THIẾU | MỘT PHẦN: quiet (working, im >= 5 phút, dùng `derive::provider::quiet_for`), denied (+ tooltip tool), limit hit, permission mode. CHƯA: cache warm / cold, loop lỗi lặp, compacting, conflict, tài nguyên, forgotten (Win `Agent` / state chưa có dữ liệu cache, loop) |
| MON-027 sensitive | THIẾU | CHƯA (cần rules + `sensitive.ignore` / deny menu, ngoài `vm/` được phép) |
| MON-028 / 029 command panel + phím backtick | CÓ từ SKELETON (`commands.rs`) | giữ; chạy lại test cũ xanh; CommandRow thêm `machine` để mở pane đúng máy |
| MON-030 away banner | CÓ (waiting, done, facts started / ended / agents / failed) | giữ; CHƯA: loops, compactions, jobs done, limit tăng (cần sửa `vm/away.rs`, ngoài phạm vi) |
| MON-031 port banner | CÓ (xem + bỏ qua) | thêm tag "+N" khi nhiều conflict (`live_conflicts`) |
| MON-032 compact (rail / footer ẩn, nút Phóng to, Esc) | cờ `compact` chỉ ẩn rail, vẫn vẽ board | CÓ: body compact thật, ẩn toolbar / detail / command panel; Esc và nút Expand thoát. CHƯA: cửa sổ phụ Phóng to mở cửa sổ chính (hiện biến chính cửa sổ compact thành app đầy đủ) |
| MON-033 nhóm Đang chờ | THIẾU | CÓ: chữ lớn, lý do (Shield cho permission), thời gian lớn, >= 5 phút đỏ + icon Clock (`LONG_WAIT_MS`), snoozed xếp cuối kèm giờ. CHƯA: job bị chặn (state Win chưa có jobs) |
| MON-034 nhóm Đang chạy / Khác | THIẾU | CÓ: icon status, title, provider, detail <= 22 ký tự, nhãn status, thời gian; trống = empty state "Đang yên" |
| MON-035 bấm dòng | THIẾU | MỘT PHẦN: thoát compact + mở pane session. CHƯA: jump sang cửa sổ terminal ngoài theo `processId` (cần lệnh `terminal.focusWindow` + `SetForegroundWindow`, chưa có trong vm / host; kiểm trên Win là cổng kiểm) |
| MON-036 snooze compact | THIẾU | CÓ: nút chuông 15 phút / bỏ snooze (toggle), dòng snoozed xuống cuối + giờ; dùng `VmModel::snooze` |

Model compact dùng `core_vm::derive::compact::compact_view` (WP-02.19), wrapper thuần `compact_model.rs`, không viết bản thứ 2.

## Nợ (machine, id)

- `vm/marks.rs::pin_key(machine, id)`: local giữ id trần (prefs `pinned` cũ vẫn hợp lệ), máy khác `machine\u{1}id`.
- `VmModel::toggle_pin_of(&SessionRef)`; `toggle_pin(id)` = local. `build_sessions` đọc pin theo `pin_key`; `tree::apply_pins` theo máy.
- `vm::board::board` + `OrbitData.snoozed` dùng `HashSet<SessionRef>`; `OrbitEvent::{OpenSession, ViewDiff}(SessionRef)`; `CommandRow.machine`.
- Root: `open_session_ref` / `view_diff_ref` chỉ mở pane khi máy là local (workspace chưa có pane máy khác, trước đây id trùng mở nhầm session local); compact thì thoát compact trước khi mở.
- Test `known_limit_pin_is_keyed_by_id_only` thành `same_id_on_two_machines_pins_and_opens_by_machine_and_id` (xanh).
- Còn lại ngoài phạm vi: rail / inbox / history / palette vẫn gọi `open_session(id)` theo id; pin từ rail cho session peer vẫn khoá theo id trần (rail cấm sửa).

## Đã đổi

- Mới: `features/orbit/{compact,compact_model,edit,signals}.rs`, `tests/compact_p46.rs` (11 test).
- Sửa: `orbit/{view,render,board,board_menu,board_actions,board_done,board_state,detail,commands,mod}.rs`, `vm/{marks,model_marks,orbit,board,tree}.rs`, `app/{banners,root_ops}.rs` (root_ops: 2 hàm `*_ref` + 1 arm; ngoài `banners/root_modes` nhưng tối thiểu), tests `board_p45*`, `ui_round5` (đổi chữ ký `open_pane(&SessionRef)`).
- i18n `apps/win/i18n/p4/{en,vi}.json`: +`compact.*`, `note.*`, `card.signal.*`, `card.renameFailed`, `banner.more`.
- `.code_index/win-monitor.md` +1 dòng. Không comment, file <= 355 dòng.

## Edge case

- Compact 0 session: empty state; 50 session: đủ 3 nhóm, vẽ 360x480 và 320x560 không panic; nội dung `overflow_x_hidden`, tên truncate (không cuộn ngang).
- Đổi tên: rỗng = xoá alias; Esc huỷ không gửi lệnh; giữ nguyên tên = không gửi lệnh; alias cắt 80 ký tự (`clean_alias`); 2 session trùng tên được phép (alias không duy nhất). Rename chỉ vẽ input khi hàng đang hiện (lọc / Done thu gọn thì từ chối, tránh edit vô hình).
- Ghi chú dài: đếm ký tự, > 1000 đổi màu lỗi, lưu cắt 1000; xoá = lưu rỗng.
- Banner chồng: away + port xếp cột; nhiều port conflict gộp 1 banner "+N" (bỏ qua từng cái).
- Id trùng 2 máy: pin, snooze, mở pane, board khoá theo (machine, id); peer không đổi tên / ghi chú.

## Test

- `cargo test --locked -j 8 --no-fail-fast`: 1009 pass, 0 fail (966 trước + 43 mới trong lúc song song với gói khác).
- `cargo clippy --locked -j 8 --all-targets -- -D warnings`: phần mới sạch. Còn 1 lỗi có sẵn do clippy 1.100: `unnecessary_filter_map` ở `src/window/frame.rs:36` (không thuộc gói; sửa là `.map` thay `.filter_map` bỏ `Some`). Tôi sửa 1 lỗi cũ `box_default` ở `tests/board_p45.rs:275`.

## Nhìn

CHƯA NHÌN: không chạy app debug / snapshot `monitor-compact`, `monitor-card-focus` trong phiên này. Ảnh dark + light cần chụp ở `docs/qa/native/win/P4.6/`.

## Treo / hot file cần thêm

- `vm/away.rs` (loops, compactions, jobs, limit), `vm/state` / `dto` (jobs, cache, loops), lệnh `terminal.focusWindow` (MON-035), sensitive (MON-027), cửa sổ phụ compact mở cửa sổ chính, detail panel chưa có Codex tách token / ContextRing.
- E2E `monitor-compact`, `monitor-cmd-panel`, `monitor-sensitive`, `monitor-clash` chưa viết (cổng kiểm P4.15).

## Vòng 1 review

| # | Xử lý |
|---|---|
| 1 | `VmModel::rename` gửi lệnh trước, chỉ patch local khi gửi được; lỗi thì tên giữ nguyên + flash `card.renameFailed`. Test rail `ui_round5` đặt `RecordingCommands`. |
| 2 | `commit_edit` bỏ qua khi `session_at` None (không ghi note mồ côi); `prune_edit` trong `refresh` / `relayout`. |
| 3 | Note > `NOTE_MAX`: nút Save disabled, Enter không lưu, popover giữ mở. |
| 4 | Enter bỏ qua khi `TextInput::is_composing` (thêm accessor `is_composing` ở `ui/kit/input.rs`). |
| 5 | `prune_edit`: target mất hoặc (đổi tên) hàng không còn hiện thì bỏ `ui.edit` và trả focus. |
| 6 | Bấm tiêu đề chỉ đổi tên khi thẻ đã chọn (bấm lần 2); lần đầu rơi xuống chọn thẻ. F2 và menu giữ nguyên. Chưa làm double-click. |
| 7 | Compact không có đổi tên / ghi chú: lệch có chủ ý, MON-024 chỉ nói card Monitor và rail; MON-032..036 không có đổi tên. |
| 8 | `open_pane` / `view_diff` với thẻ máy khác: flash `card.remoteUnavailable`, không emit event. |
| 9 | `VmModel::{pin_key_of, is_pinned, toggle_pin_auto}`; `set_pins`, `move_pin` đi qua `pin_key`; rail `menu.rs` dùng `is_pinned` / `toggle_pin_auto` (resolve máy qua `state_of`; hai máy trùng id trong rail vẫn mơ hồ vì hàng rail không mang machine). |
| LOW | `view_diff_ref` thoát compact; banner "+N" là nút bỏ qua hết (`dismiss_all_conflicts`); compact: tag + nhãn status co lại trước tên (tên `min_w` STATUS_W). `sync_focus` đã theo từng `Edit` mới nên không reset thừa. |

Test mới: ghi chú vượt max, target biến mất, rename lỗi giữ tên, pin theo máy, thẻ remote không emit.
