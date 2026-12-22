# PROGRESS win real (2026-12-22, 23)

Làm trên Linux, chưa có gì chạy trên Windows thật. W0 tới W4, W7, W8 còn nguyên.

## Xong

- W5: Turn review mở hunk của một checkpoint so với file trên đĩa; file đổi sau lúc xem thì từ chối. Câu tắt checkpoint nói đúng là xoá hết. Thứ tự checkpoint cùng giây ổn định.
- W6: nút hoàn tác sau khi lấy file từ worktree khác; file `skip-worktree` / `assume-unchanged` thì báo và không ghi.
- `discard_staged_change`: bỏ rename đã stage không ghi đè file mới ở tên cũ.
- Run: lưu config đọc lại file trước, đổi ở nơi khác thì chưa ghi, bấm lần hai mới ghi đè; nhắc đừng để secret ở env của config dùng chung; dòng log build hiện đúng; build hỏng sớm không kẹt.
- Worktree: tạo tiếp từ trong worktree không lồng đường dẫn; session đã kết thúc không chặn xoá.
- Extension: huỷ confirm không báo lỗi. Tên MCP `plugin:…` / `claude.ai …`: đọc code thì đã khớp, không sửa.
- `preview/exec.rs`: cờ `truncated` đọc sau khi luồng đọc xong, trước đó output bị cắt có lúc được coi là đủ.
- `s1_share_table`: test chờ chữ `Local Mac`, ngoài mac app hiện `Local PC`. Đã bỏ tên máy khỏi mốc.

## Test (Linux)

- `apps/win`: `lib` 1440 đạt, `suite` 1027 đạt, 4 ignored; clippy `-D warnings` sạch. `perf_orbit` đỏ 1 lần khi chạy cả bộ, chạy riêng thì đạt.
- `apps/core --workspace`: 4775 đạt, 19 lỗi. Chạy lại 19 test này trên code gốc cũng lỗi, nên không do đợt này; chưa tìm nguyên nhân từng test.
- `host-core` không biên dịch trên Linux, phải vá tạm khi test (`Cargo.toml`, `legacy.rs`, `log.rs`, `stdio.rs`). Bản vá không commit.

## Báo máy mac

Core có thêm, cần build lại:

- Channel mới `ccm:wt-take-undo {dir, path}`, core tự hỏi (`restore`). Lỗi: `unknown`, `changed`, `cancelled`, `denied`, `failed`.
- `ccm:wt-take` có thêm lỗi `flagged`.
- `ccm:cp-file-diff` không có `to`: so với cây làm việc, trả thêm `seen`. `ccm:cp-revert-hunk` nhận thêm `from` + `seen`; lỗi thêm `stale`, `whole`, `unknown`. Lời gọi cũ giữ nguyên.
- `mask_hook_text` che thêm giá trị JSON có tên khoá nhạy cảm (`"API_TOKEN": "..."`). Dùng chung cho hộp hỏi hook, `perm-allow`, `perm-deny`, handoff, thông báo đẩy, báo lỗi.

## Đợt 2 (2026-12-23)

- Dọn worktree (`features/worktree/cleanup.rs`): project có lệnh cleanup thì hiện lệnh trước, bấm "Chạy rồi xoá" mới chạy. Lệnh lỗi, hết giờ, hoặc đã đổi so với lúc xem thì dừng và không xoá worktree nào. Lệnh cleanup đã chạy trước chỗ dừng thì không hoàn tác được. Thay quyết định 2026-12-21 trong `DECISIONS.md`.
- Hook trong Settings lấy project của tab đang mở ở Workspace (`ExtensionsView::set_project`), có dòng ghi rõ lấy từ thư mục nào.
- Ghi chú: gửi `expectedMtime`, file đã đổi ở nơi khác thì không ghi, tải lại và giữ dòng vừa gõ.
- Test: `apps/win` lib 1440, suite 1029 đạt, clippy sạch. `core-desk` + `ui-api`: 1703 đạt, 5 lỗi nằm trong 19 lỗi có sẵn ở trên. Chưa xem giao diện mới bằng mắt.

Báo máy mac, core đổi thêm:

- `ccm:notes-write` nhận `expectedMtime` (số, hoặc `null` khi chưa có file); lệch thì `stale`. Không gửi thì như cũ.
- `ccm:wt-cleanup`: `.orrery/worktree.json` hỏng hoặc `cleanup` sai kiểu thì trả `config`, trước đây coi như không có lệnh.
- Bỏ thay đổi một rename đã stage (`changes::discard_file`) giờ trả lại tên cũ; tên cũ đang có file mới thì giữ file đó.
- `extensions/commands.rs::show_command` che cả secret bị escape trong JSON.

## Còn lại

- W0 tới W4, W7, W8 trên máy Windows.
- Các mục core trong handoff chưa làm: `write_with_backup`, `apply_pending`, `scrub_json`, câu hỏi cấp thư mục, cờ "đã gỡ" của `dev-reinstall`, huỷ tải bộ dựng Layout, câu hỏi tắt relay.
