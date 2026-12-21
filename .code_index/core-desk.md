# core-desk: kênh `ccm:*` của trang (tổng quan)

Đường vào: `apps/core/crates/core-desk/src/lib.rs` (`Desk::standard`, `Desk::on`, `Desk::dispatch_with`, `Ctx`, `DeskEnv`, `DeskIo`). Lib thuần, không phụ thuộc vỏ UI.

## Luồng một kênh

Native gọi `ccm:*` -> `apps/core/crates/host-core/src/ipc/mod.rs::dispatch` -> `Desk::dispatch_with` -> handler đăng ký bằng `desk.on(MODULE, "ccm:...", |ctx, args| ...)`. Gọi ngược vỏ: `ctx.host(method, params)` -> `apps/core/crates/host-core/src/hosts/mod.rs::call`. Event ra trang: `ctx.emit` / `Emitter`.

## Bảng module -> file index

| Thư mục (`apps/core/crates/core-desk/src/`) | Kênh / việc | Xem |
|---|---|---|
| `preview/` | Explorer, đọc / ghi file, Git (changes, log, branches, commit, worktree, checkpoints), search, secrets, i18n scan, scripts | `core-desk-preview.md` |
| `run/`, `layout/`, `flutter_preview/` | Run pane, XML Layout / Drawable / Flutter preview | `core-desk-run.md` |
| `devices/`, `apk/`, `capture/`, `phone/` | adb, emulator, devfs, APK size, quay màn hình, push điện thoại | `core-desk-devices.md` |
| `telegram/` (+ `mt/`) | bot, inbound, báo cáo, nút trả lời | `core-desk-telegram.md` |
| `mcp/`, `mcp_desk/` | MCP server `orrery`, tool, screenshot | `core-desk-mcp.md` |
| `disk/` | Disk host (mở file, không gian) | `core-disk.md` |
| `backup/`, `restore.rs`, `appearance.rs` | backup / khôi phục prompt, giao diện | tại file |
| `build_clean/`, `release_check/`, `libs/` | dọn build, kiểm phát hành, kiểm phiên bản lib | tại thư mục |
| `claude_hooks/`, `extensions/`, `bridge/`, `agent_status/`, `agent_data/`, `deepseek/` | cài hook / MCP / plugin, statusline, dữ liệu agent | (UI cũ đã bỏ) |
| `github/` | tài khoản GitHub (token niêm phong qua `keychain.rs`); issue qua `gh` CLI `ccm:gh-issues` (`github/issues.rs`, lỗi `gh.login` / `gh.missing` / `no-remote`); PR / CI `ccm:gh-pr`, `ccm:gh-ci` (`github/ipc.rs`), API ghi `github/api.rs::send`, theo dõi CI nền `github/ci_watch.rs::CiWatch` (30s, max 60 phút, max 8) -> `ccm:gh-event` + `desk:tg-ci` + `desk:phone-episode` | (UI cũ đã bỏ) |
| `errseen.rs` | G27 đếm lỗi đã gặp theo project + chữ ký + ngày local; kênh `ccm:error-seen` `{project, kind run|tool|pane, text, id, day}` -> `{count, prev}`; chữ ký = 20 dòng cuối chuẩn hoá (bỏ số, path, hash, ANSI) rồi sha256 16 hex, file `error-seen.json` `v:1` chỉ chứa hash (max 400 key, 60 ngày, 200 id chống đếm lặp) | tại file, `core-desk-telegram.md` |
| `cmdhist.rs` | lịch sử lệnh shell theo project, max 200, che secret; kênh `ccm:cmdhist-*` | tại file |
| `update/`, `power/`, `resources.rs`, `pages.rs`, `editors.rs`, `layouts.rs` | cập nhật, keep awake, Resources, trang phụ. `update/` (WP-10.3): `semver.rs::parse_semver` (pre `-preview.N`, so sánh theo pre), `github.rs` (`is_allowed_feed` nhận `feed-*/latest.json`, `parse_min_macos`, bỏ tag prerelease), `pick.rs::pick_asset` (version >= 5 chọn tên `_`, rồi tên cũ), `core.rs::blocked_by_min_os` (lỗi `min-os`), fetch theo max 5 hop qua `is_allowed_hop` | tại file |

## Bất biến

- Mọi kênh cần quyền file đi qua gate `preview/gate.rs` (root đã grant, realpath, không UNC, không gốc ổ).
- Xác nhận phá huỷ (xoá, cài MCP / plugin, gỡ) luôn qua dialog native của vỏ (`ctx.host("*.confirm")`), kể cả E2E (`CCM_E2E_CONFIRM`).
- Token (GitHub, Telegram) không bao giờ về trang; `keychain.rs` chỉ seal / unseal ở vỏ.
- GitHub PR / CI: lỗi đi qua `github/err.rs::clean` (che token + `mask_secrets`); event `ci.done` không mang remote URL; merge gửi `sha` head và qua confirm `ghMerge` (`apps/core/crates/host-core/src/text/preview.rs`); log job giữ max 2 MB cuối, redirect không mang Authorization.

## Liên kết

- `handoff.rs` (G3 / G10): kênh `ccm:handoff-list`, `ccm:handoff-preview`, `ccm:real-paths`; chỉ đọc, mask secret, không symlink.
- Thêm kênh: viết handler trong module, `register` ở `Desk::standard`, type dùng chung ở `packages/shared/src/*.ts`.
- Plan: `.planning/PLAN-v87-step6-*.md`. Test: `apps/core/crates/core-desk/tests/`.

## agent_status::watch (MAC-B15A)
- `probe` đọc `status.json` và emit trước, rồi mới `attach` notify watcher, rồi đọc lại (dedupe bằng `same`). Lý do: `recommended_watcher` trên macOS (FSEvents) có thể chặn worker 14 s, emit đầu tiên bị trễ theo; test `contract_p4::agent_status_watch_emits_the_same_events` chờ 5 s nên fail.
