# PROGRESS: đổi engine UI sang native (GPUI Windows, SwiftUI macOS)

Nhật ký chạy dần, mới nhất ở cuối. Trạng thái từng WP: `wp-status.json`. Lịch sử: tra bằng rg trong `progress/`, không đọc cả file.

## Tóm tắt hiện tại

- Handoff: `.planning/HANDOFF-2026-12-18-0230-win.md`. Nhánh `feat/push-phone-fixes`, chưa merge, chưa push; hẹn push 07:00 18/12.
- Mục tiêu: UI native giống hệt Orca (`SPEC-12`, gói OP1..OP10). Đang chạy: ORCA-OP1, WIN-FIX16.
- Kế: nhận 2 gói, lượt test 16 (lần đầu chạy đủ mọi crate core), merge `--no-ff`, push, rồi OP2.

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
- [~] Giao thêm WIN-VIEW8 (sonnet, xem ảnh / markdown / JSON, chỉ đọc). 3 agent đang chạy: REFS13, SPLITSEL, VIEW8. Master local e9ee2db0 chưa push.
- Phát hiện (REFS13): app native Windows chưa gọi `preview::ipc::install`, mọi kênh Git / file qua core bị từ chối trong app thật. Main cho sửa `vm/core_source.rs`. Mac cũng không gọi: cần sửa và thử trên Mac.
- [~] WIN-SPLITSEL về vòng 1: code + 11 test xanh, ảnh đạt; TRẢ LẠI vì chưa có test chuột thật qua hit-test. Màu chọn ở theme tối gần màu nền xoá (chung với Inline), để xử lý riêng.
- [~] WIN-VIEW8 về vòng 1: 46 test xanh nhưng TRẢ LẠI. `ccm:read-file` NotPorted là do test dùng `.headless()` (desk tắt), app thật có desk. Phải bỏ đường đọc thẳng đĩa khi có hub, test core thật assert chặt, nghe file đổi, giải mã ảnh từng loại, test chuột thật.
- [~] WIN-REFS13 về: agent báo 16/17, thiếu mở Push từ PR panel / Explorer. Đang review độc lập (opus).
- [x] WIN-SPLITSEL vòng 2: 17 test chuột thật, bỏ dòng nối thì 11 đỏ; sửa thêm lỗi canvas đo bounds lệch (cả Inline). CHƯA: tự cuộn khi chuột ra hẳn ngoài cửa sổ. Chờ full run.
- [~] Giao WIN-ACCESS9 (sonnet): công tắc toàn quyền file trong Cài đặt.
- [~] Review WIN-REFS13 (opus): CHƯA MERGE. H1 "Vẫn push" đẩy commit chưa quét; M1 preview cũ; M2 push bằng tài khoản cũ. Main xác nhận trong code; core (`ipc_git.rs:162`) quét và push đều theo tên nên Tauri cũng dính. TRẢ LẠI: chốt 1 hash cho preview, quét, push.
- Lỗi có sẵn, để gói sau: `features/agent/turn.rs:170` push không gửi `ref` nên luôn `denied`; hộp xác nhận quá 300 giây bấm không tác dụng và không báo; kit `Dialog` Tab kẹt khi có từ 3 điểm dừng; mở Push từ PR panel / Changes (PSH-001).
- [~] WIN-VIEW8 vòng 2 về: core thật assert chặt, bỏ đọc thẳng đĩa, YAML báo lỗi thay vì đoán. CHƯA: nghe file đổi (native chưa forward `ccm:preview-changed`: `vm/channels.rs:157`, `host/bridge.rs:76`), chọn chép chữ, cây thư mục còn `read_dir` thẳng (có từ trước). Đang review (sonnet).
- [x] WIN-ACCESS9: công tắc toàn quyền + quên thư mục trong Cài đặt > Dữ liệu, main đã đọc code, xem ảnh. Giữ sau khi mở lại: có test ở core `preview/grants.rs`, chưa thử qua app. Chờ full run.
- Cần làm tiếp sau VIEW8: cây thư mục và danh sách file còn `read_dir` thẳng (`features/files/view.rs:141,178`), nên TẮT toàn quyền vẫn xem được TÊN file ở thư mục ngoài; chuyển sang `ccm:list-dir`.
- [~] Review WIN-VIEW8 (sonnet): CHƯA MERGE, 3 HIGH (YAML lồng sâu làm tắt app, markdown nhiều link treo, ảnh động ăn RAM), 6 MED. Giao agent mới (opus) sửa + thêm liệt kê thư mục qua core và nghe file đổi.
- [x] Review vòng 2 WIN-REFS13: MERGE ĐƯỢC. Đang dọn 3 lỗi nhẹ.
- [~] Giao PUSH-SCAN10 (sonnet): web gửi `head`, quét bị cắt thì phải cảnh báo.
- [x] WIN-VIEW8 vòng 3 (opus) về: 11/11 mục, CHƯA chọn chép chữ. Đang review lại.
- [ ] Main CHƯA nhìn ảnh VIEW8 vòng 3 (hook giới hạn số ảnh / 10 phút): mở 1 lần `.jin/logs/v8c-sheet.png` (4 cảnh: denied, svg, json, markdown) trước khi commit.
- [x] Review vòng 2 WIN-VIEW8: mọi HIGH / MED đã đóng. MED "mất watch khi core khởi động lại" main bác: `CoreSource::boot` tạo HostCore 1 lần, `slot.core` và `install` là set-once, sau Ok không boot lại; "unwatch thả nhầm view khác" bác: `Subs` đếm ref (`preview/watch.rs:213`). LOW để lại: SVG filter nặng không có timeout; số nguyên lớn lệch web.
- ĐÓNG BĂNG code: không mở gói mới tới khi REFS13 + PUSH-SCAN10 về, chạy full 15, commit. Gói sau: lỗi nhỏ gom (turn.rs push, Dialog Tab, hộp xác nhận 300 s, PSH-001, màu chọn theme tối), chọn chép chữ trong Files.
- [x] PUSH-SCAN10 về: web gửi `head`, quét bị cắt thì chặn (core-desk + ui-api 1343, vitest 522, typecheck sạch). Main đang soát.
- LỖI CÓ SẴN, ưu tiên gói sau (PUSH-PHONE11): push từ điện thoại (`branches_page.dart` -> `branch.push` -> `viewer_map`) KHÔNG quét secret. Ép quét ở host-core phải kèm sửa Dart: app điện thoại cũ hiểu lỗi `secrets` thành push xong. Merge commit cũng chưa được quét.
- [~] Full 15 đang chạy (log `.jin/logs/*-15.log`), không sửa code tới khi xong.
- Brief sẵn cho đợt sau: PUSH-PHONE11 (opus, bảo mật, vá ở host-core bằng `needsConfirm`), WIN-FIX12 (sonnet).
- [x] Full 15: win 76 suite / 1576, core 98 / 2679 (chạy lại core-desk + ui-api 1343 sau khi sửa clippy), shell 50, web 4578 + 1 chập chờn (telegramTyped, chạy riêng xanh 3/3), pwa 388, relay 538; clippy sạch, typecheck sạch. Merge --no-ff vào master local, CHƯA push.
- Test web chập chờn khi máy nặng: `DevicesView.test.ts` (qr popover), `telegramTyped.test.ts` (shell pane counts). Cần sửa cách chờ.
- [~] Giao PUSH-PHONE11 (opus) + WIN-FIX12 (sonnet) trên nhánh `feat/push-phone-fixes`.
- [x] 18/12 chủ nhân duyệt, đã push `master` `dbb253b3` (9 commit). Lần push sau vẫn phải hỏi.
- [~] Chủ nhân giao con tự bấm thử app: WIN-TRY13 (sonnet), chạy app thật cách ly.
- [~] PUSH-PHONE11 về (opus): cổng ở `host-core/src/remote/secret_gate.rs`, 475 test remote xanh. Đang review bảo mật. Hở: lỗi push sau xác nhận bị app điện thoại cũ nuốt im lặng.
- Review PUSH-PHONE11 (opus): 0 HIGH, 5 MED, 5 LOW. Main cho sửa trước khi merge. Đáng chú ý, lỗi CÓ SẴN ở lõi: quét secret bỏ sót im lặng file `.env` trong thư mục có dấu cách, file bị `.gitattributes` đánh dấu nhị phân, file > 1 MB, dòng > 4096 byte (`core-desk/preview/secrets.rs`). Đang chờ kiểm bộ quét riêng của `apps/win`.
- [x] WIN-FIX12 về, main đọc code phần chính, nhận: Push ở màn turn và Changes mở chung dialog Push có xem trước; hộp quá hạn tự đóng + báo; Tab đi hết các điểm; màu chọn chữ đạt ink 4.5 / nền 1.25 (test số); CI theo hash đã push. CHƯA: panel PR native. LOW: \`gitlog/wanted.rs\` giữ yêu cầu nếu refs không nạp được, lần mở Git Log sau của repo đó tự bật dialog Push (không tự push).
- [ ] CHƯA AI NHÌN ảnh \`.jin/shots-fix12/sheet.png\` (màu chọn chữ 3 theme + dialog Push): hook max 60 ảnh / phiên đã đầy. Phiên mới mở đầu tiên.
- 18/12 CHỦ NHÂN CHỐT: commit liên tục không cần hỏi; 07:00 sáng 18/12 PUSH `master` (một lần, chỉ phần đã merge và test xanh; dò secret trước; chưa xanh thì push bản master xanh gần nhất và báo).
- [~] Giao WIN-FILESEL14 (sonnet): chọn chép chữ trong Files, cây tự cập nhật.
- 18/12 01:40 chủ nhân: "anh duyệt hết các thứ, em tự quyết định đi, anh đi ngủ". Main hiểu: tự chọn gói, tự nhận ảnh / màn mới, commit, merge, push 07:01 (cron một lần trong phiên; phiên tắt thì hẹn mất). KHÔNG tự suy ra được làm: MC-H5 cutover, đổi repo / quyền GitHub, đụng dữ liệu thật hay app đang chạy, nâng phiên bản / phát hành.
- 18/12 chủ nhân: UI native GIỐNG HỆT Orca. Quyết định ở `DECISIONS.md` mục 2026-12-18; gói đo: ORCA-SPEC15 (opus, chỉ đọc), sau đó mới code theo gói.
- [~] PHONE11 vòng 2 về (report còn để trống số test `@@TESTS@@`, main tự chạy: log `phone11-main`, `phone11-clippy`). Main đã đọc `secret_gate*`, `ipc_guard`, `secrets/*`: chưa thấy lỗi; bộ lọc nhanh `maybe_secret` bao trùm đủ `find_tokens` + `named_secrets`. Còn: reviewer độc lập (`a62d1c17828851817`) kiểm lại khi có chỗ trống (đang đủ 3 agent: TRY13, FILESEL14, ORCA-SPEC15), rồi mới commit.
- [~] ORCA-SPEC15 đang chạy (opus), kết quả `SPEC-12-orca-parity.md`.
- [x] PHONE11: main chạy lại 40 suite 2621 pass, clippy sạch. Còn review độc lập + test gateway Android.
- [x] ORCA-SPEC15 về: SPEC-12 / 12a / 12b, 230 token, 36 điểm lệch, 10 gói OP1..OP10. Main chốt 8 câu ở DECISIONS.
- Thứ tự Orca: OP1 (token, theme, font) -> OP2 (kit) -> OP3 OP4 OP5 OP6 OP9 -> OP7 OP8 -> OP10. OP1 brief `wp/ORCA-OP1.md`, giao khi có chỗ trống.
- [~] PHONE11: reviewer đang kiểm vòng 2.
- [x] WIN-TRY13 về: 28 bước đạt, 5 lỗi (1 MED), 8 mục chưa kiểm, không HIGH; đã dọn worktree + dữ liệu thử. Chưa kiểm: IME Telex thật, Quit từ tray, fast-forward / tag / so sánh Git Log, discard / amend / F7.
- [x] Reviewer PHONE11 vòng 2: MERGE được, 0 HIGH, 2 MED + LOW. Main tự sửa A B C D E + hỏi khi file allow đổi; 4 test đỏ trước. CÒN HỞ (đã biết): merge commit và file UTF-16 không được quét, im lặng.
- [~] WIN-FIX16 (sonnet), ORCA-OP1 (opus), WIN-FILESEL14 (sonnet) đang chạy.
- [x] PHONE11 commit: 40 suite 2628 pass, clippy sạch, gateway 16 pass. Chưa thử trên điện thoại thật.
- [x] WIN-FILESEL14 về, main đọc code, nhận: chọn chép chữ code + markdown, cây tự cập nhật, dòng dài. Test agent chạy xanh; suite tổng chạy ở lượt 16. CHƯA NHÌN `.jin/shots-filesel14/`. Nợ: Changes còn bản `plan_press` / `edge_hold` trùng kit (gộp ở OP6).
- [~] Main vá tiếp: quét merge commit (`--cc`) + báo `partial` cho UTF-16.
- BUG QUY TRÌNH: `full2.sh` chỉ chạy 7 / 30 crate core nên sót test đỏ `ui-base::i18n_keys_match_web_snapshot` (thiếu 6 chuỗi, đã nằm trong bản push dbb253b3). Đã thêm chuỗi, đổi script sang `--workspace`; lượt 16 là lượt đầu chạy đủ.
- [x] Main vá quét merge commit + UTF-16 (2 test đỏ trước, 225 pass, clippy sạch) và 6 chuỗi i18n; đã commit.
- [x] 02:30 Handoff mới: `.planning/HANDOFF-2026-12-18-0230-win.md`.
- [x] 02:30 dọn shell treo: 8 shell + 17 `flutter daemon` do test core để sót. [ ] Sửa gốc: test nào gọi `run-devices` với SDK thật (chi tiết ở handoff mục 6).
- [x] ORCA-OP1 về, main soát, nhận, commit. CHƯA NHÌN `.jin/shots-op1/`, CHƯA BUILD MAC. Chưa chạy đủ `apps/win` với theme mặc định mới (lượt 16).
- [x] `flutter daemon` sót: do `prompts_tests.rs` gọi `run.devices` với SDK thật; đã đổi lệnh, đếm sau host-core / ui-api = 0.
- [~] ORCA-OP2 giao opus.
- [x] WIN-FIX16 về, main đọc diff, nhận, commit. Gốc lỗi Changes / Git Log không tự nạp: closure chỉ bắt `h.ticks` nên `_guard` bị drop, watcher chết ngay; nay dùng `WatchHandle::tick()`. CHƯA NHÌN thông báo trống ở tab Staged.
- [~] Lượt 16: apps/win chạy ở worktree `D:/work/_full16/wt` (target riêng, XOÁ khi xong), core + shell + web chạy ở repo chính.
- [x] 02:43 kiểm shell: không có cái nào treo.
- [ ] Soát khoảng trống Windows native so với app đang dùng, ra `native-ui/GAP-win-native.md`: CHƯA GIAO (hook chặn vì CPU 100%), giao sonnet ngay khi lượt 16 nhả máy.
- [x] 03:15 kiểm shell: không cái nào treo; tắt 2 cây `flutter daemon` mồ côi (sinh 02:57, 03:10, do `host-core/tests/routing.rs`).
- [~] LỖI THẬT (HIGH): `HostCore::shutdown` không gọi `Desk::close`, nên thoát app thì 10 việc dọn không chạy (run đang chạy, flutter daemon, layout daemon, Telegram, ghi màn hình...). Sửa: `close_desk` chờ max 5s; `RunManager::close` + `FlutterDevices.closed` chặn mở daemon mới. Test: `desk_wire/tests.rs` (3). Đang chạy `.jin/logs/close16.sh`, đo số daemon. Lần đo rò trước chỉ chạy `--lib`, kết luận "0" khi đó là thiếu.
- [x] Lượt 16: core 4289 đạt + 1 đỏ (layer-rules, đã sửa `687a4e67`); `apps/win` ở `14d63f0c` 1622 đạt, 1 đỏ `perf_orbit::board_and_rail_modes_30x6` (ngưỡng 60ms). So xen kẽ 3 bản cũ / mới khi máy bận: ngang nhau 52 đến 95ms. PHẢI chạy lại lúc máy rảnh trước khi merge, không nới ngưỡng.
- [~] ORCA-OP2 về, main sửa thêm hàng chật (Changes, Quỹ đạo, History) + 4 dialog launch rộng 680. Đang chạy cả bộ `apps/win` (`op2m-test`, `op2m-clippy`), xanh thì commit.
- [x] `GAP-win-native.md`: 61 nhóm tính năng, 25 đủ, 13 một phần, 18 chưa có. Chặn thay Tauri: G1 thư mục / cổng / keyring dev trong bản release, G2 cài đè Tauri, G3 chưa dựng bản phát hành và chưa thử thật.
- [ ] Tiếp: commit OP2 -> merge -> OP3 + OP4 + G1 (G1 không đụng vùng OP).
- [~] Chủ nhân báo bug: đóng cửa sổ xong tray không mở lại được, mở app báo cổng bận. Gốc ở Tauri 4.1.0 (xem `wp/WIN-REOPEN18.md`), native có vài chỗ nghi tương tự: giao WIN-REOPEN18 (opus), làm trước OP3 vì chung `app/` + `window/`.
- [x] 03:27 `perf_orbit` lúc máy rảnh: 6 / 6 đạt, 46 đến 53ms (ngưỡng 60). Đã merge `--no-ff` `9e104682` vào `master` local, CHƯA push. Chưa chạy lại `apps/win` với bản sửa shutdown `77de49b1` (core đã test đủ): lượt 17 trước 07:00 phải chạy.
- [~] WIN-REOPEN18 (opus), ORCA-OP4 (opus) đang chạy. Sau REOPEN18: WIN-DATA17 + ORCA-OP3.
- [x] 03:59 Windows Update khởi động lại máy; agent REOPEN18 và OP4 dừng giữa chừng, diff còn nguyên. REOPEN18 còn 2 lỗi clippy; OP4 còn 2 test đỏ + clippy.
- [x] 04:10 Handoff mới: `.planning/HANDOFF-2026-12-18-0410-win.md`.
- [x] 04:20 WIN-REOPEN18 commit `a90c1cef`. 04:25 ORCA-OP4 commit `8dc580ef` (còn kéo đổi độ rộng, kéo thanh cuộn, chuyển động gập).
- [x] Máy chủ nhân cài 2 bản Orrery: 4.1.0 (`AppData/Local`) và 3.4.0 cũ (`Program Files`, icon Desktop trỏ vào đây). Đã báo, chủ nhân tự gỡ.
- [~] Lượt 17 trên `8dc580ef` ở worktree `D:/work/_full17` (`.jin/logs/full3.sh`). WIN-DATA17 (opus), ORCA-OP3 (opus) đang chạy ở cây chính.
- [ ] Lượt 17 xanh -> merge `8dc580ef` vào `master` -> push 1 lần lúc 07:00.
- [x] 04:53 WIN-DATA17 commit (test gói xanh, chưa qua lượt toàn bộ; lượt 18 kiểm). Bản release native CHƯA được chạy trên dữ liệu thật tới khi xong `wp/WIN-FIRSTRUN19.md` (backup lần đầu, nhập cài đặt Tauri, keychain).
- [~] 04:44 CPU 99% vì 3 lượt cargo cùng lúc: ORCA-OP3 tạm ngừng build tới khi lượt 17 xong.
