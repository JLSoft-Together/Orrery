# WIN-CLEAN-1217 Dọn qa: file Rust quá cỡ + lint UI strings

- Mục tiêu: `node scripts/native-arch-check.mjs` không còn vi phạm ở phần win + host-core + core-vm + term-core (file > 400 dòng, model > 300 dòng): tách theo trách nhiệm (module con, không đổi hành vi, không đổi API public trừ khi chỉ là đường dẫn module). Phía mac (Swift) và own-timer mac để nguyên. `node scripts/lint-ui-strings.mjs` 0 lỗi (handoff ghi: GitLogTable:74, DeviceMenu:96, FooterChips:81: kiểm lại, chuỗi đưa vào i18n đúng nền tảng). `lint-feedback` own-timer ở win (inbox, orbit, rail): mỗi cooldown một timer theo rule dự án, sửa nếu là lỗi thật.
- Phạm vi: file vi phạm trong `apps/core/crates/{host-core,core-vm,term-core}`, `apps/win/src` (trừ `apps/win/src/term/*` vừa xong có thể tách nếu vi phạm, nhưng chạy test term_paint đủ), i18n tương ứng.
- Cấm: apps/mac, apps/android, apps/e2e-native + tests shots / scene_support (gói snapshot đang chạy), wp-status.json, PROGRESS.md.
- Lệnh: `node scripts/native-arch-check.mjs`, `node scripts/lint-ui-strings.mjs`, `node scripts/lint-feedback.mjs`; sau mỗi crate tách: `cd apps/core; cargo test --locked -j 8 -p <crate>`; cuối: `cd apps/win; cargo test --locked -j 8 --no-fail-fast` + clippy `--all-targets -D warnings` ở win và crate core đã sửa. Ổ F > 20 GB (hiện ~33 GB; thiếu thì chỉ xoá `apps/*/target/debug/incremental`).
- Report: `.planning/native-ui/wp/WIN-CLEAN-1217-report.md` (bảng file trước / sau số dòng).

## Nhật ký
- 2026-12-17 host-core disk/clean.rs 1369 -> 333 + clean/{util,service,scan,remove,command,app_deps}.rs
- 2026-12-17 host-core disk/clean_dev.rs 1090 -> 215 + clean_dev/{runner,scan_js,sdk,sdk_scan,docker}.rs
- 2026-12-17 host-core disk/clean_sys.rs 679 -> 158 + clean_sys/{scan_a,scan_misc,real}.rs
- 2026-12-17 host-core disk/map.rs 967 -> 81 + map/{wire,history,dm,fsops,manage}.rs
- 2026-12-17 host-core disk/moves.rs 1278 -> 178 + moves/{wire,journal,svc,plan_run,back,app_deps}.rs
- 2026-12-17 host-core disk/organize.rs 982 -> 165 + organize/{plan,svc_a,exec,watch,runtime}.rs
- 2026-12-17 host-core disk/snap.rs 693 -> 65 + snap/{codec,store,compare,sched,runtime}.rs
- 2026-12-17 host-core disk/apps_reg.rs 557 -> 69, apps.rs 479 -> 147, apps_left.rs 430 -> 105, guard.rs 483 -> 101, ram.rs 425 -> 84 (module con cùng tên thư mục)
- 2026-12-17 host-core menu_toast.rs 402 -> 358, preview/serve.rs 423 -> 328, pty/host.rs 427 -> 241, remote/ctx.rs 412 -> 332, remote/relay.rs 425 -> 373
- 2026-12-17 host-core remote/mod.rs 497 -> 306 (api), relay_setup.rs 442 -> 239 (deploy), relay_wrangler.rs 406 -> 299 (quick), term_hub.rs 553 -> 316 (runner + tests), agent_env/presets.rs 422 -> 241, bug_report.rs 498 -> 366, ipc/chat.rs 596 -> 391 (tests ra file tests.rs)
- 2026-12-17 core-vm js_re.rs 480 -> 248, git_refs/log_state.rs 468 -> 325, collate/latin.rs 536 -> 7 (2 bảng + find), text/fold_table.rs 2351 -> 17 (6 chunk BASE + MARKS + base_of); term-core client.rs 456 -> 280
- 2026-12-17 win changes/inbox/launch/orbit board_model/vm model.rs: test ra tests.rs, changes tách tones.rs
- 2026-12-17 win own-timer: inbox/keys.rs, orbit/board_menu.rs, rail/filter.rs dùng kit::delayed (rail: Debounce thay filter_task, orbit: bỏ notice_task)
