## v116-WP-14 — DONE
- `docs/claude-code-integration.md` mục mới 11aw (home, bố cục link / hardlink / sync, loại trừ, status, login ẩn, env bị xoá, spawn, shim `.active`, homeKey + `byHome` v2, channel, giới hạn đã biết). `docs/codex-integration.md` mục 9 (sqlite riêng, backfill `codex app-server`, `.jsonl.zst` giải nén tại chỗ, email từ id_token, env). `docs/env.md`: 1 mục `ORRERY_ACCOUNTS_DIR`.
- Mọi sự thật đối chiếu code thật, ghi file:line (`accounts/{mod,layout,sync,prepare,login,status,env,channels,store}.rs`, `shell/src/{pty,shim,account_env}.rs`, `core-bridge/homekey.rs`, `limit_history.rs`).
- Lệch PLAN đã ghi rõ: code dùng `byHome` / `homeKey` (không phải `byAccount` / `configDir`); `WP-4` ghi `accountMissing` nhưng web chưa hiện toast.
- Giới hạn "squash merge" lấy từ PROGRESS dòng 79 (không có code trong accounts), ghi kèm nguồn.
- Không sửa code, không git, không đọc token. Không chạy test (chỉ docs).
