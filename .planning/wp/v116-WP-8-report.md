## v116-WP-8 — DONE
- Đã đổi:
  - core-bridge/src/homekey.rs (mới), lib.rs, Cargo.toml (sha2), statusline.rs: `record(.., home_key)` ghi `homeKey` từ `CLAUDE_CONFIG_DIR` (rỗng thì ~/.claude)
  - core-transcript/src/sidefiles/status.rs + tests.rs: giữ `homeKey` hợp lệ (12 hex thường), bỏ giá trị sai (ngoài scope brief nhưng bắt buộc, file này lọc field lạ)
  - core-store/src/extra.rs: `PlanLimits.byHome`; model.rs: `TerminalSession.codexLimits`
  - core-store/src/persist/limit_history.rs (mới) + limit_history/tests.rs: LimitHistory v2 `{version:2, byHome}`, v1 vào key system, forecast riêng từng home, tối đa 16 home; forecast.rs còn phần thuần (+ re-export LimitHistory, path cũ vẫn dùng được)
  - core-monitor/src/sidefiles.rs: `home_key` trong record, `latest_limits(records, system_key)` gom theo home, `system_key()`; monitor/extras.rs, monitor/deps.rs (`with_system_key`), Cargo.toml (dep core-bridge)
  - core-monitor/src/codex/threads.rs + publish.rs: `plan_limits_of`, mỗi terminal Codex mang `codexLimits` (không forecast); tests/codex.rs thêm assert
  - packages/shared/src/types.ts: `PlanLimits.byHome`, `TerminalSession.codexLimits`; apps/web/src/core/stores/extras.test.ts (mới); extras.ts không cần sửa (giữ nguyên object)
- Tiêu chí: 4/4 đạt.
- Audit / Review: mẫu cũ không homeKey = system; 2 home cùng lúc có state riêng (last_at, samples, resetsAt); đổi resetsAt >5 phút chỉ xoá mẫu của home đó (có test); file history hỏng hoặc rác trả rỗng, không panic (có test); top-level = home system nếu có, không thì home mới nhất; entry byHome không lồng byHome; log không in đường dẫn. Mẫu cũ trên đĩa hết hạn sau 7 ngày nên không cần migrate file statusline.
- Test: `cargo test -j 4 -p core-bridge -p core-monitor -p core-store -p core-transcript -p core-toast` → 317 passed, 2 ignored; `cargo check --workspace --all-targets` OK; clippy 4 crate: 0 cảnh báo mới (5 cũ ở core-transcript/chat, core-procs); `npm run typecheck` sạch; `npm test -w @ccm/web -- src/core src/features/usage src/features/quota src/features/next` → 349 passed.
- `home_key` đặt ở: `core_bridge::homekey::home_key(&Path) -> String` (core-bridge không phụ thuộc crate nội bộ nào; core-monitor đã nối core-bridge; core-desk cần thêm `core-bridge = { path = "../core-bridge" }` vào Cargo.toml, WP-5 làm). Kèm `system_key()`, `current_key()`, `is_home_key()`.
- Ngoài phạm vi cần main xử lý: (1) core-desk Cargo.toml thêm dep core-bridge (WP-5); (2) status line đã cài sẵn chạy bridge cũ không ghi homeKey nên tính là system cho tới khi bridge mới được cài lại ở từng home; (3) cập nhật .code_index (module core-store persist/limit_history.rs, core-bridge homekey.rs) và docs/claude-code-integration.md nếu cần; (4) test env `current_key_follows_config_dir_env` đổi biến môi trường, chạy song song được vì chỉ test này đọc CLAUDE_CONFIG_DIR trong core-bridge.
- Commit message đề xuất: feat(limits): per-account quota via homeKey, limit history v2 byHome, Codex per-thread limits
STATUS: DONE
