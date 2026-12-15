# CORE-LOOKUP + WIN-ENTITIES report

Ngày 2026-12-16.

## Phát hiện

- `facade::config_from` đã đi qua lookup: `ShellConfig::from_lookup` -> `ServeConfig::from_vars(&get)` đọc `HOME`, `USERPROFILE`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `CCM_CODEX`, `CCM_DEEPSEEK`, `CCM_VERIFY_PROCESSES` chỉ qua `get`. Không cần đổi `HostConfig` / core-serve; thiếu là chỗ chèn lookup ở `apps/win` và test chứng minh.
- Còn đọc env process (không ảnh hưởng nguồn monitor, đã bỏ qua khi `headless`): `CCM_KEYRING_SERVICE` (chỉ `devtools_gate`), `CCM_E2E_*` (core-desk), `CCM_LAYOUT_*` (chỉ `from_env`), desk wire / mcp / `chat_src`. Chưa sửa (đụng core-desk, ngoài phạm vi).

## Đã làm

- host-core `config.rs`: test `the_monitor_sources_come_from_the_lookup_not_the_process_env` (HOME, CLAUDE_CONFIG_DIR, CCM_CODEX, CCM_DEEPSEEK, CCM_VERIFY_PROCESSES, mặc định `~/.claude` / `~/.codex`).
- win `vm/core_source.rs`: `Lookup`, `host_config_with(get)`, `CoreSource::with_lookup`; `sink(tx)` bỏ `vm.snapshot()`.
- win `vm/core_feed.rs`: `Feeder::convert(&Frame)` dùng `VmFrame.snapshot` (hết lệch rev).
- win `tests/core_host.rs`: `isolate()` trả `Lookup`, bỏ `set_var`.

## Test

- host-core + core-serve + layer-rules: pass, 0 lỗi (host-core 955 + 3 ignored, layer-rules 14, core-serve tests pass). clippy `-p host-core -p core-serve -D warnings`: sạch.
- apps/shell: 52 pass. apps/win: 465 pass (gồm `core_host` 1), clippy `-D warnings`: 0 lỗi.

## Còn lại

- `CCM_KEYRING_SERVICE` / `CCM_E2E_*` / `CCM_LAYOUT_*` vẫn env process.
- Win vẫn dựng entity bằng `parts()` typed; chưa dùng `VmFrame::entities()` (JSON), không cần.
