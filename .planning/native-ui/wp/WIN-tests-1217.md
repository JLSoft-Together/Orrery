# WIN-tests-1217 Test core + win trên Windows (sau đợt mac 12-16/12)

- Mục tiêu: `cargo test --locked -j 8 --no-fail-fast` xanh trên Windows ở `apps/core` và `apps/win`, như đợt WIN-tests-1012 (đọc `WIN-tests-1012-report.md` trước: các lỗi CRLF, path, temp dir, env đã gặp).
- Danh sách đỏ (17/12 03:00, log đầy đủ: `C:\Users\dauph\AppData\Local\Temp\claude\s\950760789930\scratchpad\core-test.log`):
  - core-http --test tap: only_core_http_builds_a_trusted_tap
  - core-vm --lib: sky::tests::tile_sizes_match_palettes_css, sky::tests::data_matches_palettes_css
  - core-vm --test kit_geom: markdown_layout_golden, chart_geometry_golden
  - ffi-swift --lib: shell::tests::launch_agent_cycle_in_temp_dir; --test no_secret: no_record_carries_a_secret_except_the_web_boot
  - host-core --lib: autostart (2 test), links (2 test); --test headless: a_native_shell_answers_from_the_service_without_a_page, mcp_answers_without_tauri_or_a_page, native_shell_answers_every_workspace_mcp_tool_from_the_service, headless_native_mcp_answers_run_and_notes_without_a_page; --test routing: cli_versions_answers_like_the_old_one
  - layer-rules --test e2e_rules: crates_with_e2e_feature_have_release_channel_guard; --test edges: facade_exports_only_listed_functions, manifests_follow_edge_table (kiểm xem có phải do `[patch.crates-io]` + `apps/core/vendor/tree-sitter-scss` mới thêm ở commit 91bf73e4 không; vendor là cố ý vì build.rs gốc truyền `-Wno-unused-parameter` cho cl.exe)
  - ui-api --test contract_p4: codegen_is_stable; ui-base --test theme_generated
  - apps/win: ui_round3::file_link_opens_files_viewer_at_line (path `\` vs `/`), window_frame::startup_options_restore_saved_bounds_only_when_asked (Maximized bounds không phục hồi)
  - `npm run qa -- --no-e2e` lỗi `spawn ./gradlew ENOENT` trên Windows (scripts/qa-fast.mjs gọi gradlew; Windows cần `gradlew.bat` + cwd `apps/android` + shell)
- Cách làm: mỗi lỗi tìm nguyên nhân thật. Lỗi do Windows (CRLF checkout, `\`, temp path 8.3, env APPDATA/USERPROFILE, exe `.exe`, process) thì sửa test hoặc code cho đúng đa nền tảng (code sản phẩm sai trên Windows thì sửa code, không nới test). Golden lệch do CRLF: `.gitattributes -text` như 1012. Lỗi logic thật (vd facade / edges lệch vì mac thêm hàm) thì sửa đúng bảng / manifest, ghi lý do. Không sửa ngưỡng hiệu năng; test chạy song song flaky thì ghi lại.
- Phạm vi: test + code sửa portability trong `apps/core/crates/*`, `apps/win/tests/*` (và `apps/win/src/window/*` nếu window_frame là bug thật), `scripts/qa-fast.mjs`, `.gitattributes`. Không đổi hành vi mac.
- Cấm: apps/win/src/features/* (agent khác đang làm inbox / launch), apps/android, wp-status.json, PROGRESS.md.
- Lệnh: PowerShell, `cd apps/core; cargo test --locked -j 8 --no-fail-fast` (dùng `-p <crate>` khi lặp), `cd apps/win; cargo test --locked -j 8 --test ui_round3 --test window_frame`, `node scripts/qa-fast.mjs --dry` rồi `--no-e2e --no-cargo`.
- Report: `.planning/native-ui/wp/WIN-tests-1217-report.md` (mỗi lỗi: nguyên nhân, sửa gì, file).

## Nhật ký
- 17/12: o F day -> xoa target/debug/incremental; CRLF (tap, sky, kit_golden, gen-theme-native); autostart mac-path; links/headless/routing cwd; host-core e2e guard; layer-rules bang; no_secret tokens; win ui_round3 + window_frame monitors; qa-fast gradlew.bat. Chi tiet: WIN-tests-1217-report.md
