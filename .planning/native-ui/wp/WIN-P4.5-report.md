# WIN-P4.5 report: board + thẻ + done + menu thẻ (GPUI)

Trạng thái: PARTIAL (code + test xanh; chưa nhìn; một số dòng MON thiếu dữ liệu / widget).

Board Win có sẵn từ SKELETON (4 cột running / needs / failed / done theo mac round 6, strip, thẻ, menu 3 mục). Gói này lấp phần thiếu, dùng core-vm `derive::board` (`lane_sessions`, `done_row`, `sort_done`, `split_done`, `clip_status`, `base_name`) và `derive::groups::frozen_sort`.

## Bảng mã spec

| Dòng | Trước | Sau |
|---|---|---|
| MON-002 4 cột, strip | có (4 cột mac: error vẫn cột Failed, lệch spec đã chốt) | giữ |
| MON-003 strip + mở / thu lại | có | giữ, thêm tooltip nút thu |
| MON-004 sort | có (ghim, snooze cuối, idle) | giữ |
| MON-005 group by project / agent | THIẾU | CÓ: segmented "Nhóm theo" (status / project / agent), lane từ core `lane_sessions`, header icon + tên + count + chip "N cần bạn" viền warning, tách active / ended, lane project cần bạn lên trước |
| MON-006 lọc project | THIẾU | CÓ: chip + menu chỉ khi group by status và > 1 project; project biến mất thì về "Mọi project" |
| MON-008 freeze hover | THIẾU | CÓ cho cột (hover board chụp thứ tự, thả thì sắp lại); lane chưa freeze |
| MON-010 board rỗng | list có empty state, board không nút | CÓ: empty state + nút "Mở workspace" (`OrbitEvent::OpenWorkspace`) |
| MON-011 mất kết nối | không | CÓ: mờ 90% + banner chữ "Mất kết nối, đang hiện dữ liệu cuối" |
| MON-012 thẻ (monogram, accent trái) | status icon + provider icon | giữ; monogram / thanh accent chưa làm (đã có status row tint) |
| MON-013 chip trạng thái | clip chưa có | CÓ: `clip_status` 40 ký tự |
| MON-014 file đang đụng | THIẾU | CÓ: Working + span mở có path / access thì hiện icon File + tên file (Pencil / Eye chưa có icon, dùng File) |
| MON-015 meter ngữ cảnh | THIẾU | CÓ: `ctx_meter::meter_state` với `context_tokens` / pref `context_warn`, tone ok / warn / over, chữ "now / max" khi warn / over (ok hiện luôn thanh, chưa ẩn theo hover) |
| MON-016 more (branch, last turn, View diff) | THIẾU | CHƯA: không có dữ liệu diff lượt gần nhất; "View diff" nằm trong menu thẻ |
| MON-017 bấm / Enter / Space mở pane | bấm chỉ chọn | CÓ: Enter / Space mở pane của thẻ đang chọn; bấm vẫn chỉ chọn (giữ hành vi round 5) |
| MON-018 nút "...", chuột phải, Menu, Shift+F10 | chỉ chuột phải | CÓ: nút "..." (hover / chọn), phím Menu và Shift+F10, chặn echo chuột phải 300 ms sau phím |
| MON-019 menu thẻ riêng | 3 mục | CÓ: Mở, Xem thay đổi, Ghim / Bỏ ghim, Snooze 15 / 60 / Bỏ snooze, Subagent, Copy tên / id / cwd, Mở trong Explorer. CHƯA: fork, star project, mở VS Code, ghi chú, dismiss (cần P5+ / P4.6) |
| MON-020 menu chung | không | một phần: copy tên / id / cwd; jump terminal, copy summary / tree: chưa |
| MON-021 notice copy | THIẾU | CÓ: 1,8 s, lỗi 4 s, màu error |
| MON-022 BoardDone | thẻ thường | CÓ: timeline giờ:phút, title, "project, N file", mới nhất trước, 3 dòng + "N nữa" / "Ít hơn" |
| MON-023 subagent orbit | THIẾU | CÓ: tối đa 5 chấm theo status + số, bấm mở popover danh sách (không mở pane); menu "Subagent (N)" mở cùng popover |
| Phím | không | mũi tên / Home / End (cột, lane), scroll theo thẻ chọn |

MON-001 (dòng tóm tắt) và MON-007 (bỏ tab) đã có từ trước.

## Đã đổi

- Mới (`apps/win/src/features/orbit/`): `board_model.rs` (thuần, 346 dòng), `board_state.rs`, `board_actions.rs`, `board_menu.rs`, `board_done.rs`; `board.rs` viết lại (304 dòng); `view.rs` / `render.rs` / `mod.rs` nối; `menu_layer` chuyển sang `board_menu.rs`.
- Test: `apps/win/tests/board_p45.rs` (11 gpui test), 9 unit trong module mới.
- App tối thiểu: `apps/win/src/app/root_ops.rs` +1 arm `OrbitEvent::OpenWorkspace => show_page(Page::Workspace)`.
- i18n: `apps/win/i18n/p4/{en,vi}.json` +24 key `board.*` / `card.*`; `.code_index/win-monitor.md` cập nhật 1 dòng.
- Không comment, file < 400 dòng, màu / cỡ qua token (arch test xanh).

## Edge case

- Board rỗng: empty state + nút; shimmer khi đang nối lần đầu. Test `empty_and_stale_boards_draw`.
- 200 thẻ: cả 3 kiểu nhóm vẽ dưới 600 ms (debug), `uniform_list` cho cột, lane, done; phím tới End / Home đi đủ 200 thẻ.
- Thẻ đổi cột khi đang mở menu: menu bám theo session id, mục còn đúng, chọn "Mở" vẫn chạy (test). Session bị xoá: menu không còn mục, không vẽ.
- Done: chỉ 3 dòng, mở rộng bằng nút; sort theo giờ hoạt động cuối (idle_secs, không có `ended_at` trong `OrbitSession`).
- Chọn bằng phím: clamp ở đầu / cuối, Left / Right giữ hàng khi sang cột khác; lane chỉ 1 cột.
- Đổi nhóm agent / status: project filter chỉ tác động ở status; đổi lại thì filter cũ trở lại.

## Lệch spec / treo

- Done / ended session ở chế độ lane dùng thẻ thường (chưa dùng BoardDone).
- Freeze chỉ cho cột; focus trong board chưa tính (chỉ hover).
- Group by không lưu pref (`prefs.rs` ngoài phạm vi).
- Fork, star project, VS Code, ghi chú, dismiss, jump terminal, copy summary / tree, last turn + View diff trong card, signals: P4.6 / P5+.
- Test dùng `cx.run_until_parked` thay `cx.draw` khi có popover mở: `cx.draw` với lớp `deferred` panic arena (hạn chế harness, app chạy bình thường).

## Test

- `cargo test --locked -j 8 --no-fail-fast` trong `apps/win`: 959 passed, 1 ignored, 44 suite, 0 fail (ui_round3 + window_frame đã được gói test-fix sửa xong).
- `cargo clippy --locked -j 8 --all-targets -- -D warnings`: sạch.
- `node scripts/index-check.mjs`: lỗi có sẵn ở file khác (term-core, win-host...), không do gói này.

## Nhìn

CHƯA NHÌN: chưa chụp dark + light vào `docs/qa/native/win/P4.5/` (không có harness snapshot cho scene `monitor-*`, chưa chạy app debug để tránh đụng target chung). Chủ nhân cần duyệt: thẻ (meter, dots, nút "..."), lane header, done timeline, popover subagent, banner mất kết nối.

## Vòng 1 review

| # | Việc | Kết quả |
|---|---|---|
| 1 | nav / scroll tính cả Done ẩn khi gập | SỬA: `nav_columns(.., done_expanded)` chỉ lấy 3 dòng khi gập; `scroll_to` không cuộn quá phần đang hiện. Test `collapsed_done_hides_rows_from_keyboard_until_expanded` |
| 2 | hover vẫn sắp lại Done | SỬA: `frozen_ids` lấy thứ tự Done đang hiện, `compose` áp `frozen_sort` cho `bview.done`. Test `frozen_hover_keeps_done_order_and_unfreezes_after` |
| 3 | menu phím / nút More neo ở chuột cũ | SỬA: mỗi thẻ / dòng done ghi bounds (canvas prepaint) vào `ui.bounds`; menu phím neo góc dưới trái thẻ, không có bounds mới dùng chuột. Test `menu_anchors_to_card_bounds...` |
| 4 | Reveal | SỬA: `clean_path` bỏ `\\?\` và `\\?\UNC\`, kiểm `exists()`, không có thì flash lỗi "Không tìm thấy thư mục" (unit + test) |
| 5+6 | id trùng 2 máy | SỬA trong orbit: lane, done, frozen khoá theo `machine + id` (`skey`). Test `duplicate_ids_across_machines_stay_distinct...`. CÒN LẠI (vm / root, ngoài phạm vi): `OrbitEvent::OpenSession(id)`, `toggle_pin`, `snooze`, `snoozed` set và `vm::board::board` vẫn khoá theo id. Test `known_limit_pin_is_keyed_by_id_only` chứng minh ghim 1 thẻ ghim cả 2 máy. Main quyết có đổi vm không |

LOW đã làm: chặn echo chuột phải chỉ cùng thẻ; phím menu cho session bị lọc ẩn thì đóng menu, không mở (Enter cũng vậy); tên lane qua i18n (`board.agent.{claude,codex,other}`, "Agent khác" cho Provider::Other); snooze trả false thì flash lỗi (pin không có trạng thái lỗi, trả trạng thái bật / tắt); phím mũi tên chỉ đổi selected + detail + notify, không `refresh` (test `refresh_count` giữ nguyên). Hết snooze: `VmModel::tick` đổi tree khi snooze hết hạn nên orbit nhận `observe` và refresh (đọc code, chưa có test do tick dùng giờ thật).

Test: `tests/board_p45_r1.rs` mới (tách vì board_p45.rs vượt 400 dòng), tổng 966 passed, 0 fail; clippy `--all-targets -D warnings` sạch. i18n +5 key.
