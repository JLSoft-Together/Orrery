# PLAN: native chạy liên tục (2026-12-16)

Chủ nhân: "làm liên tục cho xong". Manager mode, max 4 agent song song, không 2 agent cùng crate / cùng app.
Git: commit từng WP sau khi test xanh; chủ nhân 16/12: xong đợt B thì push. Báo Telegram khi hết đợt.

## Bảng WP

| Đợt | WP | Phạm vi | Model | Trạng thái |
|---|---|---|---|---|
| A | VM-ENTITIES | core-vm Changes + host-core + ffi-swift DTO agents / activity / limits / spans / favorites / snoozes / conflicts; mac bỏ `monitorAttach` | opus | chạy |
| A | WIN-VIEWS | win: view rail / inbox / usage / header đọc `VmModel.host`, UI `PaneMarks` | sonnet | xong |
| A | WP-10.1 (crate + win; mac sau) | crate `core-instance` mới + `apps/win` boot | opus | chạy |
| B | MAC-VIEWS | mac: `RailTree` / `UsageReport` / header đọc `AppModel.core`; UI bookmark + lịch sử lệnh; đẩy rail context khi hub id tới | sonnet | chờ A |
| B | CORE-LOOKUP | host-core / core-serve nhận lookup cho `HOME`, `CLAUDE_CONFIG_DIR`, `CCM_CODEX`, `CCM_DEEPSEEK`, `CCM_VERIFY_PROCESSES`; win test bỏ `set_var` | sonnet | chờ A |
| B | WP-08.P10.1 | core-vm settings, shortcuts, theme, accounts, remote, telegram, update, extensions + golden | opus | chờ A (core-vm) |
| C+ | toàn bộ WP còn lại P0 đến P12 (khoảng 227) | theo `node scripts/wp-next.mjs`, mỗi đợt max 4 agent, không trùng crate / app | - | sau B, chạy tới hết; release một lần khi xong (chốt 16/12) |
