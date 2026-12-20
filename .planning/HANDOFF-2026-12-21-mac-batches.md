# HANDOFF 2026-12-21 mac (đợt 5 đến 8)

Chủ nhân: "làm liên tục", giao subagent đúng model, review rồi test, commit + push từng đợt. Không trailer.

## Đã xong (đã push tới f0ddd868..HEAD, xem `git log`)

- Đợt 5: FIX-B4 + P5.13 (menu tab, đổi tên, template / Recent / limit, CloseFlow). Gate 1312 / 0.
- Đợt 6: FIX-B5 (7 MED) + MAC-B6 (watcher FSEvents, dọn Size, popover menu, ccm:locale). FIX-B6 (opus) + FIX-B6b: RepoLocation, RepoWatchHub 1 stream / repo, LocaleSync. Gate 1369 / 0.
- Lint sạch: `lint-ui-strings` (allow 4 key), `lint-feedback` (11 timer allow có lý do), `native-arch-check` bỏ file sinh uniffi / theme.
- Đợt 7: P4.14b Inbox (section, chip popover, Hoàn tác), P10.5b (density / clearTerm / starsPanels), P5.13b (+N, F2, defaults theo project, resume, mở nhanh). FIX-B7. Gate 9: 1416 / 0.
- Đợt 8: MAC-FFI-8 (opus) `9a0442f7`: notify gom 8s (`notify_group_join`), `head_actions_plan`, `SessionRecord.provider`. `fec56cb0`: ffi-swift gọi preview ipc qua `host_core::facade::install_preview_ipc` (layer-rules A13, SPEC-00 5.3 thêm dòng).

## Đang chạy lúc viết

Gate 10 (full swift suite sau `fec56cb0`). Xanh thì `git push origin master`.

## Chờ chủ nhân

- Duyệt baseline: `inbox--*` (6), `settings-theme-grid--*` (6), `tab-strip-narrow-orrery-{dark,light}` (2), cộng các baseline đợt 2 đến 4 trong PROGRESS.
- Quyết: `starsPanels` mặc định tắt (main chọn theo rule panel solid, DECISIONS.md); F2 nhường terminal khi terminal focus; tab co giãn 88 đến 220 px; notify gộp không tính vào giới hạn 3 / project / 60s, không có nút trả lời.
- QA tay: titlebar kéo / double click, Cmd+L, chip +N, phím j / k / e / s trong popover Inbox, shimmer resume timeout, watcher git khi commit từ CLI.

## Việc kế (mac)

0. 3 test host-core fail có từ trước (find forced_c_locale, pty branch follows_checkout, remote viewer watch_events); `host-core` clippy --all-targets: unused import `open` ở `remote/secret_gate_more_tests.rs:9`. Đợt 9 (21/12) push tới HEAD: RESTORE, MCP-HEAD, FIX-B8, FIX-B9; baseline restore-picker (6) chờ duyệt; kiểm tay Nạp lại MCP với Claude + Codex thật.

1. RestorePicker LAY-009/010: mac dùng `SavedLayout` riêng, cần `RunInfo`, pref `restoreOnStart` thành ask / auto / off (report `.planning/native-ui/wp/MAC-FFI-8-report.md`).
2. PHD-014/015 nhãn thiếu MCP + Nạp lại MCP: cần đưa pty id từ `HubTerminalView.paneId` lên header pane.
3. Chip Inbox trên title bar; prune `dismissed` trong InboxModel.
4. Review đợt 8 (chưa chạy review riêng cho `9a0442f7`).
5. `npm run qa` còn 1 lỗi có sẵn: typecheck `@ccm/pwa` cần target wasm32 (`rustup target add wasm32-unknown-unknown`, chủ nhân quyết).

## Cách chạy

- Swift: `cd apps/mac && swift build --build-tests -j 4`, `ORRERY_FONTS_DIR=<repo>/assets/fonts swift test --skip-build --no-parallel`.
- Agent song song dùng `--scratch-path <scratchpad>/build-<gói>` để không giành `.build`; file dùng chung (xcstrings, AppModel, KeyMonitor) dễ vỡ build lẫn nhau, max 3 gói.
- wp-status: thêm dòng bằng sed / printf, không ghi lại cả file.
