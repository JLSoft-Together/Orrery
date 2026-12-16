# WIN-tests-1217 - report

Ket qua: core `cargo test --locked -j 8 --no-fail-fast`: 4160 pass / 2 fail (2 fail la layer-rules, da sua sau do, chay lai layer-rules 16 pass / 0 fail). win ui_round3 6/6, window_frame 6/6. qa-fast sua xong (chua chay lai ca script).

0. O F day (40 KB trong): link.exe loi 1180/1318/1140. Xoa apps/core/target/debug/incremental (63 GB, build artifact) giai phong 56 GB. Chay voi CARGO_INCREMENTAL=0.
1. CRLF checkout (autocrlf=true), khong phai bug san pham:
   - core-http tap.rs: test doc src co `\n` -> `.replace("\r\n","\n")` (tests/tap.rs).
   - core-vm sky tests: palettes.css include_str co CRLF -> chuan hoa trong galaxy_dark_block (src/sky.rs).
   - core-vm kit_geom golden: `apps/core/.gitattributes` them `crates/*/tests/kit_golden/** -text`, working tree doi ve LF.
   - ui-base codegen_is_stable: scripts/gen-theme-native.mjs --check so sanh sau khi doi CRLF -> LF.
2. Mac-path tren Windows:
   - autostart + ffi-swift launch_agent_cycle: `launch_agent_enable` kiem `Path::is_absolute` (`/Applications/...` khong tuyet doi tren Windows). Doi thanh `starts_with('/')` (plist la mac, hanh vi mac khong doi) (host-core/src/autostart.rs).
   - host-core links tests: `cwd=/x`, `/tmp` -> helper abs_dir() theo nen tang (links/tests.rs).
   - headless / routing MCP `cwd`: canonicalize tra `\\?\` bi coi la UNC -> trim prefix verbatim trong test (tests/headless.rs, tests/routing.rs).
3. Logic that:
   - layer-rules e2e guard: host-core co feature `e2e` (commit 63101141) ma khong co guard. Them host-core/build.rs (cfg orrery_release_channel) + compile_error! trong lib.rs.
   - layer-rules edges: mac them facade `ws_wake`, `ws_save_panes` va canh ffi-swift -> core-desk, core-store ma chua vao bang. Cap nhat tests/support/rules.rs + SPEC-00 muc 5.3 / bang crate.
4. ffi-swift no_secret: `CacheStateDto.tokens` la so token context, khong phai bi mat -> ALLOW_FIELDS (tests/no_secret.rs).
5. Flaky (pass khi chay rieng, fail khi chay song song toan workspace): ui-api cli_versions_answers_like_the_old_one (probe codex that, timeout), host-core disk::organize auto_pass_moves (timing). Khong sua nguong.
6. apps/win:
   - ui_round3 file_link: `\` vs `/` -> normalize trong test.
   - window_frame startup_options: tren Windows monitors() bo display khong co trong HMONITOR enumerate (test platform) nen mat vi tri da luu. San pham: fallback ve bounds logical scale 1.0 (src/window/frame.rs).
7. qa-fast: `./gradlew` -> `gradlew.bat` tren win32, spawn voi shell cho .bat (scripts/qa-fast.mjs).

Clippy: crates da sua sach trong file da sua; `-D warnings` bi chan boi 3 loi co san o core-transcript (khong thuoc phien nay) va 2 canh bao co san o core-http/tests/tap.rs:166.

Commit de xuat: fix(tests): Windows portability for core and win tests (CRLF-safe source reads, mac-path checks, verbatim cwd), add e2e release guard to host-core, update layer-rules edge/facade tables, qa-fast gradlew.bat, window monitors fallback
