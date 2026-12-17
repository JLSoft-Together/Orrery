# PROGRESS: đổi engine UI sang native (GPUI Windows, SwiftUI macOS)

Nhật ký chạy dần, mới nhất ở cuối. Trạng thái từng WP: `wp-status.json`. Lịch sử: tra bằng rg trong `progress/`, không đọc cả file.

## Tóm tắt hiện tại

- Handoff: `.planning/HANDOFF-2026-12-17-1815-win.md`. 7 gói win code xong, CHƯA COMPILE, CHƯA TEST, CHƯA NHÌN, chưa commit.
- Đang chạy: WIN-GIT8 (opus), WIN-FIND6 (sonnet); nhật ký ở cuối brief trong `wp/`.
- 17/12 ~18:25 chủ nhân CHO BUILD + TEST. Main là nơi duy nhất chạy cargo (`-j 6`, debug=0, incremental=0; dừng nếu ổ D < 80 GB). Log ở `.jin/logs/`.

## Lưu trữ

| File | Nội dung |
|---|---|
| `progress/PROGRESS-2026-12-09_16.md` | 09/12 tới trước phiên chiều 17/12: spec, G0, P0, P1, spike, WP-01, WP-02, WP-06.0 |

## Phiên 2026-12-17 chiều (sau HANDOFF-1445, máy Windows mới)

- Chủ nhân chốt: ổ cứng gần đầy, CẤM build cho tới khi chủ nhân báo dọn xong; cứ viết code. Phiên này chưa được phép commit. Luật: `wp/_win-rules-1217b.md`.
- [~] WIN-NTF11, WIN-RAIL15, WIN-LCH7, WIN-MON16, WIN-DIFFSEL: code xong, đã review và sửa, CHƯA COMPILE, CHƯA TEST, CHƯA NHÌN, chưa commit. Index đã cập nhật (0 lỗi).
- [x] 2026-12-17 16:50 Handoff mới: .planning/HANDOFF-2026-12-17-1650-win.md
- [ ] Chờ chủ nhân quyết: mở ô gõ trên toast cho pane idle (nới ngoại lệ 10), vì Claude / Codex gần như không có trạng thái waiting mà không kèm menu.
- [ ] mac: `AppController.swift` onReply đã sửa (core từ chối thì không gõ lại), cần build trên Mac.
- [ ] Khi được build: `cargo test --locked` + clippy ở `apps/win`, `host-core`, `core-vm`, `term-core`; lệnh lọc nằm trong từng report.
- Commit đề xuất (chưa chạy): `feat(win): reply box on waiting toasts, sent to the exact pane through notice_reply, refused over 2000 characters (WIN-NTF11)`; `feat(win): rail merge and split tabs, full row menu with gated items, drag rows to join, isolate or block by project, drop project heads on the canvas (WIN-RAIL15)`.
- [x] 2026-12-17 17:30 Kiểm lại handoff 1650: trạng thái không đổi; cắt PROGRESS cũ sang `progress/`.
- [~] 2026-12-17 tối: chủ nhân bảo chưa đủ ổ, code tiếp. Lượt 1: WIN-LOG11 (sonnet), WIN-SPLIT6 (sonnet), review lượt sửa cuối NTF11 / LCH7 / DIFFSEL (opus, chỉ đọc). Brief ở `wp/`. Vẫn cấm build.
- [x] Review lượt sửa cuối (opus, chỉ đọc): 3 HIGH, 1 MED, 4 LOW. Main sửa: Inbox không hiện ô trả lời với host thật (`inbox/host.rs::retag` đặt `question_id` = id + stamp), `#[gpui::test]` thừa ở `tests/launch_lch7.rs`, báo từ chối 2 lần (`answer.rs`), resume session đang chạy (`resume.rs::is_live`, `root_ops.rs`). Giao WIN-SPLIT6: tự cuộn khi nhấn yên ở dòng mép, mất vùng chọn mỗi tick watcher. Để lại (LOW): grapheme chữ Ấn Độ / jamo rời; chữ từ chối của toast không đổi theo ngôn ngữ cho tới khi mở lại app. CHƯA COMPILE.
- Nhớ: `apps/core` là edition 2021, KHÔNG dùng `if a && let ...`; `apps/win` là 2024, dùng được.
- [~] WIN-LOG11 vòng 1 xong phần chính (PARTIAL), giao vòng 2: kéo chia + nhớ bố cục, ngày custom, test gpui, menu chip. 18h: ổ D trống 212 GB nhưng chủ nhân CHƯA cho build.
- WIN-LOG11 vòng 2 xong, WIN-SPLIT6 xong (PARTIAL cả hai). Main nối F4 / Open source (`app/tools.rs::open_source`, `root_ops.rs::open_source`). Tiếp: review 2 gói, rồi WIN-GIT8 (brief đã viết). CPU 100% do app ngoài, hook chặn mở agent, đang chờ.
- Review WIN-SPLIT6: 1 HIGH (patch dựng từ diff đã bỏ khoảng trắng), 3 MED, 5 LOW. Gộp vào WIN-GIT8 phần 0, giao opus vì là đường ghi / xoá code.
- [x] Main sửa review WIN-SPLIT6: khoá ghi theo diff đang hiện, `rebuild` fetch lại khi đang tải, xác nhận bỏ hunk so lại patch + side, nút revert ở hàng Pad, popup Options chặn mouse-down; 3 test mới trong `tests/diff_split.rs`. CHƯA COMPILE.
- CPU 100% một phần do 2 lệnh `find /` agent bỏ quên, đã dừng; luật cấm quét ổ ghi vào `_win-rules-1217b.md`.
- [x] Review WIN-LOG11: 2 HIGH (biến thể lặp trong commands.rs; mở từ thư mục con thì diff rỗng), 2 MED (tab active lệch sau khi bỏ tab lạ, múi giờ). Main sửa hết, có test. Mac dùng `desk_log::list_refs` thẳng trong ffi nên còn lỗi thư mục con. CHƯA COMPILE.
- [~] WIN-GIT8 (opus) và WIN-FIND6 (sonnet) đã giao, đang chạy.
- [x] 2026-12-17 18:15 Handoff mới: .planning/HANDOFF-2026-12-17-1815-win.md
- [ ] Lỗi có sẵn do WIN-GIT8 tìm ra: thiếu `GIT_LITERAL_PATHSPECS=1` ở `vm/git_process.rs::command` (xoá nhầm file), SecretGuard cho qua khi diff lỗi, stage được file conflict. Đã bảo agent GIT8 sửa.
- [~] 17/12 ~18:25 chủ nhân cho build. Chạy test `apps/core` (term-core, core-vm, host-core) trước, log `.jin/logs/core-test-1217.log`; `apps/win` chờ GIT8 + FIND6 xong.
- [~] WIN-FIND6 viết xong (PARTIAL: Ctrl+Enter mở nhóm phải cần `WorkspaceView::open_file_right`, chưa có include-glob, double-click giữ tab). WIN-GIT8 ghi đã sửa 3 lỗi có sẵn, test chưa chạy. Xếp `cargo check --all-targets` apps/win sau test core, log `.jin/logs/win-check-1.log`.
- [~] WIN-GIT8 báo xong, report `wp/WIN-GIT8-report.md`, chưa compile. Không còn agent nào chạy.
- [x] Nối nút Open Log của Changes (`app/tools.rs::open_log`, `root_ops.rs::open_log`).
- [~] Chủ nhân nhắc làm liên tục. Giao review WIN-GIT8 (opus, chỉ đọc) trong lúc build.
- [x] Test `apps/core` (term-core, core-vm, host-core): 75 suite, 1804 pass, 0 fail, 10 ignored; gồm git_ops, find, git_log, answer. Log `.jin/logs/core-test-1217.log`.
- [x] Review WIN-GIT8 (opus): 8 HIGH, 8 MED, 7 LOW, CHƯA ĐẠT, danh sách `wp/WIN-GIT8-review.md`. KHÔNG dùng nút ghi của Changes trên repo thật trước khi sửa. `cargo check` apps/win: lib sạch sau khi thêm import `AppContext`, còn lỗi lifetime `tests/find_win6.rs:22`.
- [~] Chủ nhân treo máy cho con tự chạy liên tục. Thứ tự: test apps/win (`.jin/logs/win-build-3.log`, `win-test-1.log`) -> sửa fail -> giao sửa WIN-GIT8 theo `wp/WIN-GIT8-review.md` (opus) -> review FIND6 + lượt sửa LOG11/SPLIT6 -> clippy -> chụp scene_shots -> wp-status, index, handoff. Commit vẫn CHƯA được phép.
- [x] Chủ nhân cho phép commit. Đã commit local lên nhánh `feat/win-native-1217` (4 commit, master giữ nguyên d6fb08ff), CHƯA push. Push vẫn cần chủ nhân cho phép.
- Chủ nhân chốt: khi đợt này xong thì merge `feat/win-native-1217` vào master, KHÔNG squash (giữ từng commit). Điều kiện con tự đặt: test + clippy xanh và WIN-GIT8 hết HIGH. Push chưa được phép.
- [x] apps/win compile sạch, chạy cả bộ: 61 suite, 1329 pass, 6 fail, 3 file test dừng giữa chừng (rail_win15, ui_round3, ui_round5). Main sửa. WIN-GIT8 vòng 2 giao lại opus.
- [x] apps/win: CẢ BỘ TEST XANH, 62 suite, 1342 pass, 0 fail (`.jin/logs/win-test-6.log`). Sửa: Git Log tải thừa trang, test không mở PTY thật nữa (`term::LocalPty`, StartOpts.pty), đồ thị commit sang `ui/kit/log_graph.rs`. Đã commit. Tiếp: clippy, review FIND6, GIT8 vòng 2.
- [x] Clippy apps/win: phần của main sạch (cài component clippy + rustfmt cho 1.100.1). Còn lỗi ở test GIT8 đang viết dở.
- [x] Clippy apps/core (term-core, core-vm, host-core, ffi-swift) sạch với -D warnings. Đang check apps/shell.
- [x] (SAI: lượt check apps/shell này thật ra hỏng ở Cargo.lock, xem dòng dưới) Review FIND6 + sửa của main (sonnet): 0 HIGH, 3 MED, 9 LOW (MED: git grep LC_ALL=C không gập chữ hoa có dấu; mở thư mục không phải repo ghi đè tab đã nhớ; Alt+Shift+F ngoài repo mất focus). Đang chụp 7 cảnh mới (`tests/scene_support/tools.rs`).
- [x] Chụp 14 ảnh 7 màn mới (`.jin/shots-1217`), main đã xem 7 màn: sửa harness thiếu icon (`with_assets`), menu Options bị ép dòng, tiêu đề hunk đè dòng code, cột TODO. Ảnh mẫu cũ (baseline, không icon) CHƯA ghi lại, chờ chủ nhân duyệt.
- Chủ nhân DUYỆT chụp đè bộ ảnh mẫu (`apps/win/tests/shots/baseline`, có icon) và các màn mới. Chụp lại toàn bộ sau khi GIT8 + FIND6 vòng 2 xong, trước khi merge. Lời duyệt này chỉ cho ảnh, không gồm push hay ô gõ toast.
- [~] WIN-GIT8 vòng 2 báo sửa hết 23 lỗi, test của gói xanh. Giao opus review vòng 2. Main chạy các suite agent chưa chạy. Ghi nhớ: `mergeConflicts.ts` (app Tauri) còn M3, M4, ngoài phạm vi.
- [x] Suite main chạy sau GIT8 vòng 2: apps/win 11 suite 79 pass, core-vm 43 suite 456 pass, 0 fail. Đã commit nhánh. Chờ review vòng 2 và FIND6 vòng 2.
- [~] Review GIT8 vòng 2: CHƯA MERGE, còn 1 HIGH (patch 1 hunk áp nhầm đoạn lặp), 3 MED, 4 LOW. Main tự sửa.
- [x] Main sửa review GIT8 vòng 2 (V2-H1, M1, M2, M3, L1, L2), test `tests/changes_git8_round2.rs` đỏ trước xanh sau. Để lại LOW: V2-L3 (U+FFFD), V2-L4 (staged > 8 MB). FIND6 vòng 2 xong. Đang chạy lượt kiểm tổng *-9.
- [x] Review GIT8 vòng 3 (cùng người vòng 2): MERGE ĐƯỢC. Sửa thêm `-U3` cho mọi diff dùng làm patch và xoá message Amend sau khi push (41e97201). Đang chạy lượt kiểm tổng *-11; xanh thì chụp baseline, handoff, merge --no-ff vào master.
- [x] Lượt kiểm tổng *-11: apps/win 67 suite 1408 pass; apps/core 81 suite 2511 pass; clippy cả hai sạch; 0 fail. ĐÍNH CHÍNH: apps/shell CHƯA từng compile trong đợt này, 2 lần báo OK là sai (lock thiếu `qrcode` từ trước đợt). Đã `cargo update --workspace` (thêm đúng qrcode 0.15.0), đang check lại, log `shell-check-12.log`.
- [x] apps/shell: `toast.rs` gọi `post_to_serve` sai chỗ từ 15/12, sửa; test 50 pass, 0 fail (`shell-test-13.log`).
- [x] Chụp đè baseline 207 ảnh (chủ nhân đã duyệt). Nhìn ảnh ra 2 lỗi: tab có 2 dấu X (sửa `ui/kit/tab.rs`), 2 cảnh hộp thoại chụp không ra hộp thoại (sửa `scene_support/launch.rs`). Clippy apps/win sạch lại.
- [x] Handoff mới: .planning/HANDOFF-2026-12-17-2000-win.md. Chạy lại test apps/win lần cuối (`win-test-12.log`), xanh thì commit và merge.
- [x] Lượt 12 apps/win: 67 suites 1408 pass 0 fail. Commit và merge --no-ff vào master local, chưa push.
- Chủ nhân 17/12: đồng ý push (đã push master a687e5bd), ô gõ toast cho agent vừa xong và đang rảnh (ngoại lệ 10 mở rộng), sửa `mergeConflicts.ts`. Làm trên nhánh `feat/toast-reply-idle`: toast `done:<id>` mang `idle {terminalId, since}`, `answer.rs` kiểm lượt, `idle`, ô nhập trống trước khi gõ. Core 1285 pass. Đang review opus + full.sh 13.
- [~] Chủ nhân nhắc làm liên tục. Gói kế: WIN-REFS13 (opus), WIN-SPLITSEL (sonnet), brief ở `wp/`, luật `wp/_win-rules-1217c.md` (build được). Giao sau khi full.sh 13 xong và nhánh `feat/toast-reply-idle` đã merge.
- [x] Review ô gõ toast (opus): CHƯA MERGE, 3 HIGH (ô không hiện trong app thật), 1 MED. Đã sửa Windows: `pane_index` không để key tab đè id pty; trạng thái lúc gửi đọc thẳng store (`turn_of`); trang Thông báo nối core 2 chiều (`vm/notify_sync.rs`, trước đây chỉ ghi pref riêng), test vòng thật ở `tests/core_host.rs`. Mac CHƯA hỗ trợ: backend `electron` làm `toast.show` thiếu body, `parse_full` trả None; cần máy Mac để sửa và thử.
- LOW để lại: session có shell nền thoát sau khi xong lượt thì toast cũ bị từ chối; dòng trích dẫn `>>>>>>> chữ` trong Markdown bị coi là dấu conflict.
- [x] Full 14 + chạy lại phần sửa: win 67 suite, core 98 suite, shell 50, web / pwa / relay xanh, clippy sạch. Commit 4, merge --no-ff vào master local, CHƯA push. Giao WIN-REFS13 + WIN-SPLITSEL trên nhánh `feat/win-git-refs`.
