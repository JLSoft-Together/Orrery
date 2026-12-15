# core-vm: Settings, phím tắt, remote, accounts, telegram, update, extensions (WP-08.P10.1)

View-model thuần cho P10, port từ web, khớp TS qua golden. Không IO: host đọc / ghi prefs, gọi bridge.
Report: `.planning/native-ui/wp/WP-08.P10.1-report.md`. Theme custom / random đã có ở `ui-base::theme::{custom,random}` (xem `ui-base-theme.md`), P10.1 không port lại.

## Module (`apps/core/crates/core-vm/src/`)
- `settings/`:
  - `registry.rs`: 11 trang `SETTINGS_PAGES`, alias cũ `LEGACY_PAGES`, `resolve_page`, `load_page` / `take_legacy_reminders` (pref `ccm.settings.page`), `SettingsEnv::has`, `page_visible`, `entries(mac)`, `next_entries(mac)`, `NOTIFY_ROWS`; bảng mục ở `entries_data.rs` (sinh từ TS).
  - `search.rs::search_settings` (fold riêng: NFD, bỏ dấu, `đ`, rồi lowercase; query có dấu khớp chính xác trước).
  - `lock.rs::{page_lock, locked_pages}`, `setup.rs::pending_setup`, `bug_report.rs` (`format_bytes`, `diff_crashes`, `is_noise`, `UiErrorGate`, seen-set), `error_log.rs::ErrorLog` (max 300, cắt 2000 UTF-16), `backup.rs`, `tour.rs` (+ `can_offer_whats_new`), `flash.rs::flash_folds`.
- `shortcuts/`: `keys.rs` (token / code, `parse_chord`, `chord_from_event`), `defaults.rs` (bảng mac / win, `GLOBAL_DEFAULTS`, `format_keys`, `key_combo`), `bindings.rs::Bindings` (override `ccm.shortcuts` giữ thứ tự, `validate_binding`, `set_binding`, `override_action`, `take_dirty` báo cần ghi pref), `mru.rs`, `palette_chord.rs`.
- `remote/`: `connect_flow.rs::reduce_connect` (state machine wizard), `connect_check.rs` (`run_check` đồng bộ nhận closure), `connect_usb.rs`, `guard.rs`, `install.rs` (`is_https_url` tự viết, không có crate URL), `menu.rs` (dùng `derive::inbox_answer::menu_sig`), `push.rs`. `remoteSummary` không ở đây (SPEC-08a P4.0).
- `accounts/`: `chip.rs` (menu chip footer, WP-08.P4.16, xem `core-vm-agent-tools.md`), `view.rs` (`normalize_group` chỉ giữ id, email, plan, loggedIn, homeKey, loginExpiresAt; không token), `pick.rs`, `switch_gate.rs`, `expiry.rs` (chỉ ISO 8601).
- `telegram/{helpers,store}.rs`: topic, link, countdown, `pick_chat`, `add_topic`. Inbound submit ở host-core.
- `update/`: `state.rs`, `changelog.rs` + `changelog_data.rs` / `changelog_old.rs` (37 bản), `tips.rs` (`tip_keys` đọc `Bindings`, `TipsStore`).
- `extensions/`: `entries.rs`, `catalog.rs` (bản sao `CATALOG`, golden `ext_claims` báo khi lệch), `hooks.rs`.
- `js.rs` thêm `js_num`, `js_number` dùng chung.

## Golden
- Target (`apps/web/src/golden/targets.ts`): `set_*` (registry, lock, setup, bug_report, backup, misc), `sk_*` (keys, reserved, defaults, mru, palette_chord, format, bindings), `remote_*` (7), `acct_*` (4), `tg_*`, `upd_*`, `ext_*`.
- Helper web: `golden/{settings,shortcuts,p10misc}.ts` + `.test.ts` (kịch bản có state: localStorage, store Pinia), `golden/{remote,accounts}.test.ts`.
- Runner Rust: `tests/golden_fns/{settings,shortcuts,remote,accounts,p10_misc}.rs`; `mod.rs` gọi lần lượt ở nhánh `_`.
- `set_registry` nặng (~1,7 MB) vì input chứa đủ bảng mục + bảng `t()`.

## Ranh giới
- WP-04.11 (registry phím + focus + menu mac) dùng `shortcuts::*` ở đây; chưa có `focus`, `menu`, adapter keymap Win / `MenuSpec` mac, `workspaceAction`.
- Host cần: ghi pref khi `Bindings::take_dirty`, bridge `ui-api` cho telegram / remote / accounts / extensions / update (WP-08.P10.2).
